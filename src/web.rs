use crate::{Job, engine, project};
use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    extract::{Json, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};
use tokio::sync::mpsc;
use tower_http::cors::CorsLayer;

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
    project::book(&root)
        .context("The web workspace needs a Canon project. Run canon init first")?;
    let listener = tokio::net::TcpListener::bind((host.as_str(), port)).await?;
    let address = listener.local_addr()?;
    println!("Canon web workspace listening at http://{address}");
    axum::serve(listener, router(root)).await?;
    Ok(())
}

pub async fn launch(root: PathBuf) -> Result<()> {
    project::book(&root).context("The webview needs a Canon project. Run canon init first")?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move { axum::serve(listener, router(root)).await });
    let url = format!("http://{address}");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let browser = std::env::var("CANON_WEBVIEW_BIN").unwrap_or_else(|_| "chromium".to_owned());
    let mut command = std::process::Command::new(browser);
    command
        .arg("--app=".to_owned() + &url)
        .arg("--new-window")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().context("Canon needs Chromium to launch its webview window. Install Chromium or run canon serve for a browser URL.")?;
    println!("Canon webview opened at {url}");
    let status = tokio::task::spawn_blocking(move || child.wait()).await??;
    server.abort();
    anyhow::ensure!(status.success(), "The Canon webview closed with {status}");
    Ok(())
}

fn router(root: PathBuf) -> Router {
    let state = AppState {
        root: Arc::new(root),
    };
    Router::new()
        .route("/", get(index))
        .route("/api/project", get(project_info))
        .route("/api/files", get(files))
        .route("/api/file", get(file))
        .route("/api/save", post(save))
        .route("/api/write", post(write))
        .route("/api/audit", post(audit))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}

async fn project_info(State(state): State<AppState>) -> Result<impl IntoResponse, ApiRejection> {
    let book = project::book(&state.root).map_err(ApiRejection::from)?;
    let sources = project::sources(&state.root, true).map_err(ApiRejection::from)?;
    Ok(Json(serde_json::json!({
        "book": book,
        "stats": project::stats(&sources)
    })))
}

async fn files(State(state): State<AppState>) -> Result<impl IntoResponse, ApiRejection> {
    let sources = project::sources(&state.root, true).map_err(ApiRejection::from)?;
    let mut entries = sources
        .into_iter()
        .map(|source| {
            serde_json::json!({
                "path": source.path,
                "chars": source.text.chars().count()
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
    State(state): State<AppState>,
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
    State(state): State<AppState>,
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
    State(state): State<AppState>,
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

async fn audit(State(state): State<AppState>) -> Result<impl IntoResponse, ApiRejection> {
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
    if relative == "canon.toml" {
        return Ok(root.join(relative_path));
    }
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
