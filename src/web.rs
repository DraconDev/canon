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
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::sync::mpsc;

#[derive(Clone)]
struct AppState {
    root: Arc<PathBuf>,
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

pub async fn launch(root: PathBuf) -> Result<()> {
    if root == Path::new(".") && !root.join("canon.toml").exists() {
        let url = "http://127.0.0.1:43127";
        if let Ok(res) = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(3))
            .build()?
            .get(format!("{url}/api/project"))
            .send()
            .await
            && res.status().is_success()
            && res.headers().contains_key("x-canon-workspace")
        {
            return open_browser(url);
        }
        anyhow::bail!(
            "Start the local workspace with ./scripts/workspace or specify a project with canon -p PATH"
        );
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
    };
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
fn selected(root: &Path, id: &str) -> Result<PathBuf> {
    let path = if id.is_empty() {
        root.to_owned()
    } else {
        ensure!(
            id.len() <= 80 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'),
            "Invalid book ID"
        );
        let path = library_dir(root)?.join(id);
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
    req.extensions_mut().insert(AppState { root });
    Ok(next.run(req).await)
}
fn title(root: &Path) -> Result<String> {
    let table = fs::read_to_string(root.join("canon.toml"))?.parse::<toml::Table>()?;
    Ok(table
        .get("title")
        .and_then(|v| v.as_str())
        .or_else(|| table.get("concept")?.as_str()?.split('.').next())
        .unwrap_or("Untitled")
        .chars()
        .take(100)
        .collect())
}
async fn library(State(state): State<AppState>) -> Result<impl IntoResponse, ApiRejection> {
    let mut books = vec![serde_json::json!({"id":"","title":title(&selected(&state.root,"")?)?})];
    let dir = library_dir(&state.root)?;
    if dir.exists() {
        for entry in fs::read_dir(dir).context("Cannot list books")?.flatten() {
            let id = entry.file_name().to_string_lossy().into_owned();
            if let Ok(path) = selected(&state.root, &id)
                && let Ok(name) = title(&path)
            {
                books.push(serde_json::json!({"id":id,"title":name}));
            }
        }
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
    let n = project::chapters(&sources).count() + 1;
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
    Ok(Json(serde_json::json!({
        "book": book,
        "title": title(&state.root)?,
        "words":project::chapters(&sources).map(|f|f.text.split_whitespace().count()).sum::<usize>(),
        "stats": project::stats(&sources)
    })))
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
                entries.push(serde_json::json!({
                    "path": format!("reports/{}", entry.file_name().to_string_lossy()),
                    "chars": text.chars().count(),
                    "readonly": true
                }));
            }
        }
    }
    entries.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(Json(entries))
}

async fn file(
    axum::Extension(state): axum::Extension<AppState>,
    Query(query): Query<FileQuery>,
) -> Result<impl IntoResponse, ApiRejection> {
    let path = safe_path(&state.root, &query.path).map_err(ApiRejection::from)?;
    let text =
        std::fs::read_to_string(path).map_err(|error| ApiRejection(anyhow::Error::from(error)))?;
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
        return Err(ApiRejection(anyhow::anyhow!(
            "Only existing manuscript, bible, and document files can be edited"
        )));
    }
    project::replace(&path, &request.text).map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({ "saved": request.path })))
}

async fn write(
    axum::Extension(state): axum::Extension<AppState>,
    Json(request): Json<WriteRequest>,
) -> Result<impl IntoResponse, ApiRejection> {
    if !(1..=12).contains(&request.chapters) {
        return Err(ApiRejection(anyhow::anyhow!(
            "Chapters must be between 1 and 12"
        )));
    }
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
        return Err(ApiRejection(anyhow::anyhow!("Unknown run type")));
    }
    if !(1..=12).contains(&request.chapters) {
        return Err(ApiRejection(anyhow::anyhow!(
            "Chapters must be between 1 and 12"
        )));
    }
    let id = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| ApiRejection(anyhow::Error::from(error)))?
            .as_millis()
    );
    let initial = RunRecord {
        id: id.clone(),
        kind: request.kind.clone(),
        task: request.task.clone(),
        status: "queued".into(),
        logs: Vec::new(),
        output: None,
        error: None,
    };
    write_run(&state.root, &initial)?;
    let root = (*state.root).clone();
    tokio::spawn(async move {
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let mut record = initial;
        record.status = "running".into();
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
            job.map(|job| tokio::spawn(engine::execute(root.clone(), job, sender.clone())));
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
                .and_then(|result| result.map(|_| ()))
        } else {
            Ok(())
        };
        match result {
            Ok(()) => {
                record.status = "completed".into();
            }
            Err(error) => {
                record.status = "failed".into();
                record.error = Some(format!("{error:#}"));
            }
        }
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
    Ok(Json(serde_json::from_str::<RunRecord>(&text).map_err(
        |error| ApiRejection(anyhow::Error::from(error)),
    )?))
}

async fn report(
    axum::Extension(state): axum::Extension<AppState>,
    Json(request): Json<WriteRequest>,
) -> Result<impl IntoResponse, ApiRejection> {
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

struct ApiRejection(anyhow::Error);

impl From<anyhow::Error> for ApiRejection {
    fn from(error: anyhow::Error) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiRejection {
    fn into_response(self) -> axum::response::Response {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: format!("{:#}", self.0),
            }),
        )
            .into_response()
    }
}
