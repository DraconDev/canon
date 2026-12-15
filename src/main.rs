mod engine;
mod model;
mod project;
mod web;
use anyhow::Result;
use clap::{Parser, Subcommand};
use project::Book;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version,
    about = "Canon · full-context book and document writer. Launch without a command for the web workspace."
)]
struct Cli {
    #[arg(long, short, global = true, default_value = ".")]
    project: PathBuf,
    #[command(subcommand)]
    command: Option<Command>,
}
#[derive(Subcommand)]
enum Command {
    /// Serve the browser workspace
    Serve {
        #[arg(long, default_value_t = 3000)]
        port: u16,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
    },
    /// Create a new book
    Init {
        path: PathBuf,
        #[arg(long, default_value = "Anonymous")]
        author: String,
        #[arg(long)]
        concept: String,
        #[arg(long, default_value = "")]
        style: String,
    },
    #[command(flatten)]
    Work(Job),
}
#[derive(Subcommand)]
pub enum Job {
    /// Inspect project inputs offline
    Context,
    /// Draft, review and save the next chapters
    Write {
        #[arg(long, default_value_t = 1)]
        chapters: usize,
        #[arg(long, default_value = "")]
        task: String,
    },
    /// Check continuity and save cited findings
    Audit,
    /// Produce a report from a source folder
    Generate {
        #[arg(long)]
        sources: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "Compare the sources and explain differences.")]
        task: String,
    },
    /// Assemble chapters into one Markdown file
    Compile {
        #[arg(long, default_value = "book.md")]
        output: PathBuf,
    },
}
#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        None => web::launch(cli.project).await,
        Some(Command::Serve { host, port }) => web::serve(cli.project, host, port).await,
        Some(Command::Init {
            path,
            author,
            concept,
            style,
        }) => project::init(
            &path,
            Book {
                author,
                style,
                concept,
            },
        ),
        Some(Command::Work(job)) => {
            let root = match &job {
                Job::Generate { sources, .. } => sources.clone(),
                _ => cli.project,
            };
            let status_root = root.clone();
            engine::cli_status(&status_root, "Starting", true, None);
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let pump = tokio::spawn(async move {
                while let Some(line) = rx.recv().await {
                    println!("{line}")
                }
            });
            let result = engine::execute(root, job, tx).await;
            pump.await?;
            engine::cli_status(
                &status_root,
                if result.is_ok() {
                    "Completed"
                } else {
                    "Failed"
                },
                false,
                result.as_ref().err().map(|e| e.to_string()).as_deref(),
            );
            result
        }
    }
}
