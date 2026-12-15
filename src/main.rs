mod engine;
mod model;
mod project;
mod web;
use anyhow::Result;
use clap::{Parser, Subcommand};
use project::Book;
use std::io::Write;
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
        }) => {
            project::init(
                &path,
                Book {
                    author,
                    style,
                    concept,
                },
            )?;
            println!(
                "Initialized Canon project at {}\nNext: canon -p {}   (or add sources to bible/ and documents/, then run canon -p {} write --chapters 5)",
                path.display(),
                path.display(),
                path.display()
            );
            Ok(())
        }
        Some(Command::Work(job)) => {
            let root = match &job {
                Job::Generate { sources, .. } => sources.clone(),
                _ => cli.project,
            };
            let status_root = root.clone();
            let mut initial_logs = Vec::new();
            engine::cli_status(&status_root, "Starting", true, None, &initial_logs);
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
            let pump_root = status_root.clone();
            let pump = tokio::spawn(async move {
                let mut logs = Vec::new();
                let mut stdout_open = true;
                while let Some(line) = rx.recv().await {
                    if stdout_open && writeln!(std::io::stdout(), "{line}").is_err() {
                        stdout_open = false;
                    }
                    logs.push(line.clone());
                    if logs.len() > 8 {
                        logs.remove(0);
                    }
                    engine::cli_status(&pump_root, &line, true, None, &logs);
                }
                logs
            });
            let result = engine::execute(root, job, tx).await;
            initial_logs = pump.await?;
            engine::cli_status(
                &status_root,
                if result.is_ok() {
                    "Completed"
                } else {
                    "Failed"
                },
                false,
                result.as_ref().err().map(|e| e.to_string()).as_deref(),
                &initial_logs,
            );
            result
        }
    }
}
