use crate::{Job, engine, project};
use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    extract::{Json, Path as AxumPath, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::sync::{Mutex, mpsc};

#[derive(Clone)]
struct AppState {
    root: Arc<PathBuf>,
    active_runs: Arc<Mutex<HashSet<PathBuf>>>,
}

fn canonical_root(root: &Path) -> PathBuf {
    fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf())
}

struct ActiveRunGuard {
    active_runs: Arc<Mutex<HashSet<PathBuf>>>,
    key: PathBuf,
}

impl Drop for ActiveRunGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.active_runs.try_lock() {
            guard.remove(&self.key);
        } else if let Ok(handle) = tokio::runtime::Handle::try_current() {
            let active = self.active_runs.clone();
            let key = self.key.clone();
            handle.spawn(async move {
                active.lock().await.remove(&key);
            });
        }
    }
}

async fn acquire_run_guard(state: &AppState) -> Result<ActiveRunGuard, ApiRejection> {
    let key = canonical_root(&state.root);
    let mut active = state.active_runs.lock().await;
    if !active.insert(key.clone()) {
        return Err(ApiRejection::conflict(anyhow::anyhow!(
            "Another run is already in progress for this book"
        )));
    }
    Ok(ActiveRunGuard {
        active_runs: state.active_runs.clone(),
        key,
    })
}

#[derive(Serialize)]
struct ApiError {
    error: String,
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
}

#[derive(Deserialize)]
struct SaveRequest {
    path: String,
    text: String,
}

#[derive(Deserialize)]
struct WriteRequest {
    task: String,
    #[serde(default = "one")]
    chapters: usize,
}

fn one() -> usize {
    1
}

pub async fn serve(root: PathBuf, host: String, port: u16) -> Result<()> {
    project::book(&root)?;
    let listener = tokio::net::TcpListener::bind((host.as_str(), port)).await?;
    let address = listener.local_addr()?;
    ensure!(
        address.ip().is_loopback(),
        "Canon only serves local connections"
    );
    println!("Canon workspace listening at http://{address}");
    axum::serve(listener, router(root, address.to_string())).await?;
    Ok(())
}

async fn workspace_up(url: &str) -> bool {
    let Ok(client) = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(3))
        .build()
    else {
        return false;
    };
    matches!(
        client.get(format!("{url}/api/project")).send().await,
        Ok(res) if res.status().is_success() && res.headers().contains_key("x-canon-workspace")
    )
}

pub async fn launch(mut root: PathBuf) -> Result<()> {
    if root == Path::new(".") && !root.join("canon.toml").exists() {
        let example = PathBuf::from("examples/million-context");
        if example.join("canon.toml").exists() {
            if workspace_up("http://127.0.0.1:35238").await {
                return open_browser("http://127.0.0.1:35238");
            }
            root = example;
        } else {
            let url = "http://127.0.0.1:43127";
            if workspace_up(url).await {
                return open_browser(url);
            }
            anyhow::bail!(
                "Start the local workspace with ./scripts/workspace or specify a project with canon -p PATH"
            );
        }
    }
    project::book(&root).context("Choose an initialized Canon project")?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let address = listener.local_addr()?;
    let server =
        tokio::spawn(async move { axum::serve(listener, router(root, address.to_string())).await });
    let url = format!("http://{address}");
    if let Err(error) = open_browser(&url) {
        eprintln!("{error}")
    }
    println!("Serving {url} until Ctrl+C");
    server.await??;
    Ok(())
}

fn open_browser(url: &str) -> Result<()> {
    println!("Canon workspace: {url}");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut cmd = std::process::Command::new("rundll32");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = std::process::Command::new("xdg-open");
    let status = command
        .arg(url)
        .status()
        .context("Could not open your default browser")?;
    ensure!(status.success(), "Open {url} in your browser");
    Ok(())
}

fn router(root: PathBuf, address: String) -> Router {
    let state = AppState {
        root: Arc::new(root),
        active_runs: Arc::new(Mutex::new(HashSet::new())),
    };
    router_with_state(state, address)
}

fn router_with_state(state: AppState, address: String) -> Router {
    Router::new()
        .route("/api/brief", post(brief))
        .route("/api/chapter", post(new_chapter))
        .route("/api/export", get(export))
        .route("/api/project", get(project_info))
        .route("/api/activity", get(activity))
        .route("/api/files", get(files))
        .route("/api/file", get(file))
        .route("/api/save", post(save))
        .route("/api/write", post(write))
        .route("/api/report", post(report))
        .route("/api/run", post(start_run))
        .route("/api/runs", get(runs))
        .route("/api/run/{id}", get(run_status))
        .route("/api/audit", post(audit))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            select_book,
        ))
        .route("/", get(index))
        .route("/api/books", get(library).post(create_book))
        .layer(axum::middleware::from_fn(
            move |req: axum::extract::Request, next: axum::middleware::Next| {
                let address = address.clone();
                async move {
                    let headers = req.headers();
                    if headers.get("host").and_then(|h| h.to_str().ok()) != Some(address.as_str())
                        || headers
                            .get("origin")
                            .is_some_and(|o| o != format!("http://{address}").as_str())
                        || (req.method() == "POST" && !headers.contains_key("x-canon-request"))
                    {
                        return StatusCode::FORBIDDEN.into_response();
                    }
                    let mut response = next.run(req).await;
                    response
                        .headers_mut()
                        .insert("x-canon-workspace", "1".parse().unwrap());
                    response
                        .headers_mut()
                        .insert("cache-control", "no-store".parse().unwrap());
                    response
                        .headers_mut()
                        .insert("x-frame-options", "DENY".parse().unwrap());
                    response
                }
            },
        ))
        .with_state(state)
}

async fn index() -> Html<String> {
    Html(
        std::env::var_os("CANON_DEV_INDEX")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_else(|| include_str!("../web/index.html").into()),
    )
}

// Books created in the workspace stay outside the source folders sent to Savant.
fn library_dir(root: &Path) -> Result<PathBuf> {
    let dir = root.join(".canon-books");
    ensure!(!dir.is_symlink(), "Linked libraries are unavailable");
    Ok(dir)
}
fn examples_dir(root: &Path) -> Option<PathBuf> {
    let canon = root.canonicalize().ok()?;
    let parent = canon.parent()?;
    (parent.file_name()?.to_str() == Some("examples") && !parent.is_symlink())
        .then(|| parent.to_path_buf())
}
fn selected(root: &Path, id: &str) -> Result<PathBuf> {
    let path = if id.is_empty() {
        root.to_owned()
    } else {
        ensure!(
            id.len() <= 80 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'),
            "Invalid book ID"
        );
        let path = if let Some(slug) = id.strip_prefix("ex-") {
            ensure!(!slug.is_empty(), "Invalid book ID");
            examples_dir(root).context("Unknown book")?.join(slug)
        } else {
            library_dir(root)?.join(id)
        };
        ensure!(path.is_dir() && !path.is_symlink(), "Unknown book");
        path
    };
    safe_path(&path, "canon.toml")?;
    Ok(path)
}
async fn select_book(
    State(state): State<AppState>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, ApiRejection> {
    let id = req
        .headers()
        .get("x-canon-book")
        .map(|h| h.to_str().unwrap_or("!"))
        .unwrap_or("");
    let root = Arc::new(selected(&state.root, id)?);
    req.extensions_mut().insert(AppState {
        root,
        active_runs: state.active_runs.clone(),
    });
    Ok(next.run(req).await)
}
fn title(root: &Path) -> Result<String> {
    project::title(root)
}
fn book_entry(id: &str, path: &Path) -> Option<serde_json::Value> {
    let name = title(path).ok()?;
    let book = project::book(path).ok()?;
    let sources = project::sources(path, true).ok()?;
    let chapters = project::chapters(&sources).count();
    let words: usize = project::chapters(&sources)
        .map(|f| f.text.split_whitespace().count())
        .sum();
    let docs = sources
        .iter()
        .filter(|f| f.path.starts_with("documents/"))
        .count();
    let reports = fs::read_dir(path.join("reports"))
        .ok()
        .map(|rd| {
            rd.flatten()
                .filter(|e| {
                    e.file_type().is_ok_and(|k| k.is_file())
                        && e.path().extension().is_some_and(|ext| {
                            ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("txt")
                        })
                })
                .count()
        })
        .unwrap_or(0);
    let vols = project::volumes(path).map(|v| v.len()).unwrap_or(0);
    let chars: usize = sources.iter().map(|f| f.text.chars().count()).sum();
    Some(serde_json::json!({
        "id": id,
        "title": name,
        "author": book.author,
        "concept": book.concept,
        "chapters": chapters,
        "words": words,
        "volumes": vols,
        "documents": docs,
        "reports": reports,
        "tokens": chars.div_ceil(4)
    }))
}
async fn library(State(state): State<AppState>) -> Result<impl IntoResponse, ApiRejection> {
    let current_path = selected(&state.root, "")?;
    let current_canon = current_path.canonicalize().ok();
    let mut books = vec![
        book_entry("", &current_path)
            .unwrap_or_else(|| serde_json::json!({"id":"","title":title(&current_path).unwrap_or_else(|_| "Untitled".into())})),
    ];
    let dir = library_dir(&state.root)?;
    if dir.exists() {
        for entry in fs::read_dir(dir).context("Cannot list books")?.flatten() {
            let id = entry.file_name().to_string_lossy().into_owned();
            if let Ok(path) = selected(&state.root, &id)
                && let Some(item) = book_entry(&id, &path)
            {
                books.push(item);
            }
        }
    }
    if let Some(ex_dir) = examples_dir(&state.root)
        && let Ok(entries) = fs::read_dir(ex_dir)
    {
        let mut siblings = Vec::new();
        for entry in entries.flatten() {
            let slug = entry.file_name().to_string_lossy().into_owned();
            let id = format!("ex-{slug}");
            if let Ok(path) = selected(&state.root, &id)
                && path.canonicalize().ok() != current_canon
                && let Some(item) = book_entry(&id, &path)
            {
                siblings.push(item);
            }
        }
        siblings.sort_by(|a, b| {
            b["tokens"]
                .as_u64()
                .cmp(&a["tokens"].as_u64())
                .then_with(|| a["title"].as_str().cmp(&b["title"].as_str()))
        });
        books.extend(siblings);
    }
    Ok(Json(books))
}
async fn activity(State(state): State<AppState>) -> Result<impl IntoResponse, ApiRejection> {
    let path = state.root.join(".canon/cli-status.json");
    if !path.exists() {
        return Ok(Json(
            serde_json::json!({"running":false,"message":"","logs":[]}),
        ));
    }
    let body = fs::read_to_string(path).context("Cannot read CLI activity")?;
    let mut value: serde_json::Value =
        serde_json::from_str(&body).context("Invalid CLI activity")?;
    #[cfg(target_os = "linux")]
    if value["running"].as_bool() == Some(true)
        && let Some(pid) = value["pid"].as_u64()
        && !Path::new(&format!("/proc/{pid}")).exists()
    {
        value["running"] = serde_json::json!(false);
    }
    Ok(Json(value))
}
#[derive(Deserialize)]
struct Brief {
    title: String,
    author: String,
    concept: String,
    style: String,
}
impl Brief {
    fn config(&self, mut table: toml::Table) -> Result<String> {
        ensure!(
            !self.title.trim().is_empty() && !self.concept.trim().is_empty(),
            "Enter a title and a premise"
        );
        for (k, v) in [
            ("title", &self.title),
            ("author", &self.author),
            ("concept", &self.concept),
            ("style", &self.style),
        ] {
            table.insert(k.into(), toml::Value::String(v.trim().into()));
        }
        Ok(toml::to_string_pretty(&table)?)
    }
}
async fn create_book(
    State(state): State<AppState>,
    Json(b): Json<Brief>,
) -> Result<impl IntoResponse, ApiRejection> {
    let config = b.config(toml::Table::new())?;
    let dir = library_dir(&state.root)?;
    fs::create_dir_all(&dir).context("Cannot create library")?;
    let staged = tempfile::Builder::new()
        .prefix(".new-")
        .tempdir_in(&dir)
        .context("Cannot create book")?;
    let id = format!(
        "book-{}",
        staged
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .trim_start_matches(".new-")
    );
    project::init(
        staged.path(),
        project::Book {
            author: b.author,
            concept: b.concept,
            style: b.style,
        },
    )?;
    project::replace(&staged.path().join("canon.toml"), &config)?;
    fs::rename(staged.path(), dir.join(&id)).context("Cannot store book")?;
    let _ = staged.keep();
    Ok(Json(serde_json::json!({"id":id})))
}
async fn brief(
    axum::Extension(state): axum::Extension<AppState>,
    Json(b): Json<Brief>,
) -> Result<Json<bool>, ApiRejection> {
    let path = state.root.join("canon.toml");
    let table = fs::read_to_string(&path)
        .context("Cannot read brief")?
        .parse::<toml::Table>()
        .context("Invalid brief")?;
    project::replace(&path, &b.config(table)?)?;
    Ok(Json(true))
}
#[derive(Deserialize)]
struct Chapter {
    title: String,
}
async fn new_chapter(
    axum::Extension(state): axum::Extension<AppState>,
    Json(ch): Json<Chapter>,
) -> Result<impl IntoResponse, ApiRejection> {
    let sources = project::sources(&state.root, true)?;
    let n = project::next_chapter_number(&sources);
    let path = project::chapter(n);
    let title = if ch.title.trim().is_empty() {
        format!("Chapter {n}")
    } else {
        ch.title.trim().to_owned()
    };
    project::save(&state.root.join(&path), &format!("# {title}\n\n"))?;
    Ok(Json(
        serde_json::json!({"path":path.to_string_lossy().replace(std::path::MAIN_SEPARATOR,"/")}),
    ))
}
async fn export(
    axum::Extension(state): axum::Extension<AppState>,
) -> Result<Json<String>, ApiRejection> {
    let sources = project::sources(&state.root, true)?;
    Ok(Json(
        project::chapters(&sources)
            .map(|f| f.text.trim())
            .collect::<Vec<_>>()
            .join("\n\n"),
    ))
}

async fn project_info(
    axum::Extension(state): axum::Extension<AppState>,
) -> Result<impl IntoResponse, ApiRejection> {
    let book = project::book(&state.root).map_err(ApiRejection::from)?;
    let sources = project::sources(&state.root, true).map_err(ApiRejection::from)?;
    let volumes = project::volumes(&state.root).map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({
        "book": book,
        "title": title(&state.root)?,
        "words":project::chapters(&sources).map(|f|f.text.split_whitespace().count()).sum::<usize>(),
        "stats": project::stats(&sources),
        "volumes": volumes,
        "engine": crate::model::status()
    })))
}

fn report_sort_key(path: &str) -> Option<(usize, usize)> {
    let stem = path.strip_prefix("reports/")?.strip_suffix(".md")?;
    let (chapter, index) = stem.split_once('-')?;
    if chapter.is_empty()
        || index.is_empty()
        || !chapter.bytes().all(|b| b.is_ascii_digit())
        || !index.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some((chapter.parse().ok()?, index.parse().ok()?))
}

fn report_meta(text: &str) -> (String, &'static str) {
    if text.contains("Model review fallback enabled") {
        return ("Fallback".into(), "fallback");
    }
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((num, _)) = trimmed.split_once(" possible conflicts")
            && let Ok(n) = num.trim().parse::<usize>()
        {
            if n == 0 {
                return ("0 conflicts".into(), "ok");
            }
            let label = if n == 1 {
                "1 conflict".into()
            } else {
                format!("{n} conflicts")
            };
            return (label, "conflict");
        }
        break;
    }
    ("Report".into(), "report")
}
fn file_sort_key(path: &str) -> (u8, usize, usize, &str) {
    if path.starts_with("reports/") {
        if let Some((chapter, index)) = report_sort_key(path) {
            (1, chapter, index, path)
        } else {
            (2, 0, 0, path)
        }
    } else {
        (0, 0, 0, path)
    }
}

async fn files(
    axum::Extension(state): axum::Extension<AppState>,
) -> Result<impl IntoResponse, ApiRejection> {
    let sources = project::sources(&state.root, true).map_err(ApiRejection::from)?;
    let mut entries = sources
        .into_iter()
        .map(|source| {
            serde_json::json!({
                "path": source.path,
                "chars": source.text.chars().count(),
                "heading":source.text.lines().next().and_then(|l|l.strip_prefix("# ")).unwrap_or("")
            })
        })
        .collect::<Vec<_>>();
    if let Ok(report_dir) = std::fs::read_dir(state.root.join("reports")) {
        for entry in report_dir.flatten() {
            let path = entry.path();
            if entry
                .file_type()
                .map(|kind| kind.is_file())
                .unwrap_or(false)
                && path.extension().is_some_and(|extension| {
                    extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("txt")
                })
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                let heading = if path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
                {
                    text.lines()
                        .find(|l| !l.trim().is_empty())
                        .and_then(|l| l.trim().strip_prefix("# "))
                        .unwrap_or("")
                } else {
                    ""
                };
                let (badge, badge_kind) = report_meta(&text);
                entries.push(serde_json::json!({
                    "path": format!("reports/{}", entry.file_name().to_string_lossy()),
                    "chars": text.chars().count(),
                    "heading": heading,
                    "badge": badge,
                    "badge_kind": badge_kind,
                    "readonly": true
                }));
            }
        }
    }
    entries.sort_by(|a, b| {
        let pa = a["path"].as_str().unwrap_or("");
        let pb = b["path"].as_str().unwrap_or("");
        file_sort_key(pa).cmp(&file_sort_key(pb))
    });
    Ok(Json(entries))
}

async fn file(
    axum::Extension(state): axum::Extension<AppState>,
    Query(query): Query<FileQuery>,
) -> Result<impl IntoResponse, ApiRejection> {
    let path = safe_path(&state.root, &query.path).map_err(ApiRejection::from)?;
    let text = std::fs::read_to_string(path)
        .map_err(|error| ApiRejection::from(anyhow::Error::from(error)))?;
    Ok(Json(serde_json::json!({
        "path": query.path,
        "text": text
    })))
}

async fn save(
    axum::Extension(state): axum::Extension<AppState>,
    Json(request): Json<SaveRequest>,
) -> Result<impl IntoResponse, ApiRejection> {
    let path = safe_path(&state.root, &request.path).map_err(ApiRejection::from)?;
    if !path.exists() || request.path == "canon.toml" || request.path.starts_with("reports/") {
        return Err(ApiRejection::from(anyhow::anyhow!(
            "Only existing manuscript, bible, and document files can be edited"
        )));
    }
    project::replace(&path, &request.text).map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({ "saved": request.path })))
}

const MAX_CHAPTERS_PER_RUN: usize = 50;

fn validate_chapters(chapters: usize) -> Result<(), ApiRejection> {
    if !(1..=MAX_CHAPTERS_PER_RUN).contains(&chapters) {
        return Err(ApiRejection::from(anyhow::anyhow!(
            "Chapters must be between 1 and {MAX_CHAPTERS_PER_RUN}"
        )));
    }
    Ok(())
}

async fn write(
    axum::Extension(state): axum::Extension<AppState>,
    Json(request): Json<WriteRequest>,
) -> Result<impl IntoResponse, ApiRejection> {
    validate_chapters(request.chapters)?;
    let _guard = acquire_run_guard(&state).await?;
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let root = (*state.root).clone();
    let worker = tokio::spawn(async move {
        engine::execute(
            root,
            Job::Write {
                chapters: request.chapters,
                task: request.task,
            },
            sender,
        )
        .await
    });
    let mut logs = Vec::new();
    while let Some(line) = receiver.recv().await {
        logs.push(line);
    }
    worker
        .await
        .map_err(|error| ApiRejection::from(anyhow::anyhow!(error)))?
        .map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({ "ok": true, "logs": logs })))
}

#[derive(Deserialize)]
struct RunRequest {
    kind: String,
    task: String,
    #[serde(default = "one")]
    chapters: usize,
}
#[derive(Serialize, Deserialize, Clone)]
struct RunRecord {
    id: String,
    kind: String,
    task: String,
    status: String,
    logs: Vec<String>,
    output: Option<String>,
    error: Option<String>,
    #[serde(default)]
    pid: u32,
    #[serde(default)]
    created_at: u64,
    #[serde(default)]
    updated_at: u64,
}
fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}
fn normalize_output_path(root: &Path, path: PathBuf) -> Option<String> {
    let rel_path = path
        .strip_prefix(root)
        .ok()
        .or_else(|| {
            let canon = canonical_root(root);
            path.strip_prefix(&canon).ok()
        })
        .unwrap_or(&path);
    let rel = rel_path
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    safe_path(root, &rel).ok().map(|_| rel)
}
fn reconcile_run_with_active(root: &Path, record: &mut RunRecord, is_active: bool) -> bool {
    if !matches!(record.status.as_str(), "running" | "queued") {
        return false;
    }
    let my_pid = std::process::id();
    let dead_other_pid = {
        #[cfg(target_os = "linux")]
        {
            record.pid != 0
                && record.pid != my_pid
                && !Path::new(&format!("/proc/{}", record.pid)).exists()
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = my_pid;
            false
        }
    };
    let orphaned_same_or_zero = (record.pid == my_pid || record.pid == 0) && !is_active;
    if dead_other_pid || orphaned_same_or_zero {
        record.status = "failed".into();
        record.error = Some("Interrupted by server restart".into());
        let _ = write_run(root, record);
        return true;
    }
    false
}
async fn reconcile_run(state: &AppState, record: &mut RunRecord) -> bool {
    if !matches!(record.status.as_str(), "running" | "queued") {
        return false;
    }
    let is_active = state
        .active_runs
        .lock()
        .await
        .contains(&canonical_root(&state.root));
    reconcile_run_with_active(&state.root, record, is_active)
}
fn run_path(root: &Path, id: &str) -> Result<PathBuf> {
    ensure!(
        id.len() <= 80 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'),
        "Invalid run ID"
    );
    Ok(root.join(".canon").join("runs").join(format!("{id}.json")))
}
fn write_run(root: &Path, run: &RunRecord) -> Result<()> {
    let path = run_path(root, &run.id)?;
    fs::create_dir_all(path.parent().context("Missing run directory")?)?;
    project::replace(&path, &serde_json::to_string_pretty(run)?)?;
    Ok(())
}
async fn start_run(
    axum::Extension(state): axum::Extension<AppState>,
    Json(request): Json<RunRequest>,
) -> Result<impl IntoResponse, ApiRejection> {
    if !matches!(request.kind.as_str(), "write" | "report" | "audit") {
        return Err(ApiRejection::from(anyhow::anyhow!("Unknown run type")));
    }
    validate_chapters(request.chapters)?;
    let guard = acquire_run_guard(&state).await?;
    let now = now_millis();
    let pid = std::process::id();
    let mut id = format!("{pid}-{now}");
    if run_path(&state.root, &id).is_ok_and(|p| p.exists()) {
        for seq in 1..1000u32 {
            let candidate = format!("{pid}-{now}-{seq}");
            if run_path(&state.root, &candidate).is_ok_and(|p| !p.exists()) {
                id = candidate;
                break;
            }
        }
    }
    let initial = RunRecord {
        id: id.clone(),
        kind: request.kind.clone(),
        task: request.task.clone(),
        status: "queued".into(),
        logs: Vec::new(),
        output: None,
        error: None,
        pid,
        created_at: now,
        updated_at: now,
    };
    write_run(&state.root, &initial)?;
    let root = (*state.root).clone();
    tokio::spawn(async move {
        let _guard = guard;
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let mut record = initial;
        record.status = "running".into();
        record.updated_at = now_millis();
        let _ = write_run(&root, &record);
        let job = match record.kind.as_str() {
            "write" => Some(Job::Write {
                chapters: request.chapters,
                task: record.task.clone(),
            }),
            "audit" => Some(Job::Audit),
            _ => None,
        };
        let worker =
            job.map(|job| tokio::spawn(engine::execute_run(root.clone(), job, sender.clone())));
        let report_worker = if record.kind == "report" {
            let task = record.task.clone();
            Some(tokio::spawn(engine::generate_report(
                root.clone(),
                task,
                sender,
            )))
        } else {
            drop(sender);
            None
        };
        while let Some(line) = receiver.recv().await {
            record.logs.push(line);
            record.updated_at = now_millis();
            let _ = write_run(&root, &record);
        }
        let result = if let Some(worker) = worker {
            worker
                .await
                .map_err(|error| anyhow::anyhow!(error))
                .and_then(|result| result)
        } else if let Some(worker) = report_worker {
            worker
                .await
                .map_err(|error| anyhow::anyhow!(error))
                .and_then(|result| result.map(Some))
        } else {
            Ok(None)
        };
        match result {
            Ok(output) => {
                record.status = "completed".into();
                record.output = output.and_then(|p| normalize_output_path(&root, p));
            }
            Err(error) => {
                record.status = "failed".into();
                record.error = Some(format!("{error:#}"));
            }
        }
        record.updated_at = now_millis();
        let _ = write_run(&root, &record);
    });
    Ok(Json(serde_json::json!({"id":id,"status":"queued"})))
}
async fn run_status(
    axum::Extension(state): axum::Extension<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<impl IntoResponse, ApiRejection> {
    let path = run_path(&state.root, &id)?;
    let text = fs::read_to_string(path).context("Run not found")?;
    let mut record = serde_json::from_str::<RunRecord>(&text)
        .map_err(|error| ApiRejection::from(anyhow::Error::from(error)))?;
    reconcile_run(&state, &mut record).await;
    Ok(Json(record))
}
fn run_id_timestamp(id: &str) -> Option<u64> {
    id.split('-').nth(1)?.parse().ok()
}
async fn runs(
    axum::Extension(state): axum::Extension<AppState>,
) -> Result<impl IntoResponse, ApiRejection> {
    let dir = state.root.join(".canon").join("runs");
    if !dir.exists() {
        return Ok(Json(Vec::<RunRecord>::new()));
    }
    if dir.is_symlink() {
        return Err(ApiRejection::from(anyhow::anyhow!(
            "Linked runs folder is unavailable"
        )));
    }
    let is_active = state
        .active_runs
        .lock()
        .await
        .contains(&canonical_root(&state.root));
    let mut items = Vec::new();
    for entry in fs::read_dir(&dir).context("Cannot list runs")?.flatten() {
        let path = entry.path();
        if !entry.file_type().is_ok_and(|kind| kind.is_file())
            || path.extension().is_none_or(|ext| ext != "json")
        {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(mut record) = serde_json::from_str::<RunRecord>(&text) else {
            continue;
        };
        reconcile_run_with_active(&state.root, &mut record, is_active);
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis().min(u64::MAX as u128) as u64)
            .unwrap_or(0);
        items.push((record, mtime));
    }
    items.sort_by(|(a, a_mtime), (b, b_mtime)| {
        let a_ts = a.updated_at.max(a.created_at);
        let b_ts = b.updated_at.max(b.created_at);
        let a_id_ts = run_id_timestamp(&a.id).unwrap_or(0);
        let b_id_ts = run_id_timestamp(&b.id).unwrap_or(0);
        (b_ts, b_id_ts, *b_mtime, &b.id).cmp(&(a_ts, a_id_ts, *a_mtime, &a.id))
    });
    let records: Vec<RunRecord> = items.into_iter().take(20).map(|(r, _)| r).collect();
    Ok(Json(records))
}

async fn report(
    axum::Extension(state): axum::Extension<AppState>,
    Json(request): Json<WriteRequest>,
) -> Result<impl IntoResponse, ApiRejection> {
    let _guard = acquire_run_guard(&state).await?;
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let root = (*state.root).clone();
    let worker =
        tokio::spawn(async move { engine::generate_report(root, request.task, sender).await });
    let mut logs = Vec::new();
    while let Some(line) = receiver.recv().await {
        logs.push(line);
    }
    let path = worker
        .await
        .map_err(|error| ApiRejection::from(anyhow::anyhow!(error)))?
        .map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({"ok":true,"path":path,"logs":logs})))
}

async fn audit(
    axum::Extension(state): axum::Extension<AppState>,
) -> Result<impl IntoResponse, ApiRejection> {
    let _guard = acquire_run_guard(&state).await?;
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let root = (*state.root).clone();
    let worker = tokio::spawn(async move { engine::execute(root, Job::Audit, sender).await });
    let mut logs = Vec::new();
    while let Some(line) = receiver.recv().await {
        logs.push(line);
    }
    worker
        .await
        .map_err(|error| ApiRejection::from(anyhow::anyhow!(error)))?
        .map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({ "ok": true, "logs": logs })))
}

fn safe_path(root: &Path, relative: &str) -> Result<PathBuf> {
    ensure!(!relative.contains('\\'), "Invalid file path");
    let relative_path = Path::new(relative);
    ensure!(
        relative_path
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_))),
        "Invalid file path"
    );
    let mut checked = root.to_path_buf();
    for part in relative_path.components() {
        checked.push(part);
        ensure!(!checked.is_symlink(), "Linked paths are unavailable");
    }
    if relative == "canon.toml" {
        return Ok(root.join(relative_path));
    }
    ensure!(
        relative_path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt") || ext.eq_ignore_ascii_case("md"))
            && !relative.split('/').any(|s| s.starts_with('.')),
        "Choose a visible text file"
    );
    let first = relative_path
        .components()
        .next()
        .context("Missing file path")?
        .as_os_str()
        .to_string_lossy();
    ensure!(
        matches!(
            first.as_ref(),
            "manuscript" | "bible" | "documents" | "reports"
        ),
        "Only project text folders are available"
    );
    let path = root.join(relative_path);
    ensure!(path.starts_with(root), "Path escapes project");
    Ok(path)
}

struct ApiRejection(StatusCode, anyhow::Error);

impl ApiRejection {
    fn conflict(error: anyhow::Error) -> Self {
        Self(StatusCode::CONFLICT, error)
    }
}

impl From<anyhow::Error> for ApiRejection {
    fn from(error: anyhow::Error) -> Self {
        Self(StatusCode::BAD_REQUEST, error)
    }
}

impl IntoResponse for ApiRejection {
    fn into_response(self) -> axum::response::Response {
        (
            self.0,
            Json(ApiError {
                error: format!("{:#}", self.1),
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn concurrent_run_endpoints_return_409_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("book");
        project::init(
            &root,
            project::Book {
                author: "Tester".into(),
                style: "Crisp".into(),
                concept: "Lock test".into(),
            },
        )
        .unwrap();

        let active_runs = Arc::new(Mutex::new(HashSet::new()));
        active_runs.lock().await.insert(canonical_root(&root));
        let state = AppState {
            root: Arc::new(root.clone()),
            active_runs: active_runs.clone(),
        };

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, router_with_state(state, address.to_string())).await
        });
        let url = format!("http://{address}");
        let client = reqwest::Client::builder().no_proxy().build().unwrap();

        for (route, body) in [
            (
                "/api/run",
                serde_json::json!({"kind": "write", "task": "next", "chapters": 1}),
            ),
            (
                "/api/write",
                serde_json::json!({"task": "next", "chapters": 1}),
            ),
            (
                "/api/report",
                serde_json::json!({"task": "summarize", "chapters": 1}),
            ),
            ("/api/audit", serde_json::json!({})),
        ] {
            let res = client
                .post(format!("{url}{route}"))
                .header("x-canon-request", "1")
                .json(&body)
                .send()
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::CONFLICT, "route {route}");
        }

        active_runs.lock().await.clear();
        server.abort();
    }

    #[test]
    fn validate_chapters_bounds() {
        assert!(validate_chapters(0).is_err());
        assert!(validate_chapters(1).is_ok());
        assert!(validate_chapters(20).is_ok());
        assert!(validate_chapters(50).is_ok());
        assert!(validate_chapters(51).is_err());
    }
}
