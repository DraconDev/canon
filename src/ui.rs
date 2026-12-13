use crate::{
    Job, engine,
    model::MODEL,
    project::{self, Book},
};
use anyhow::{Result, ensure};
use crossterm::event::{self, Event, KeyCode as K, KeyEventKind, KeyModifiers};
use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph, Wrap},
};
use std::{io::IsTerminal, path::PathBuf, time::Duration};
use tokio::sync::mpsc;

const MENU: [&str; 6] = [
    "New book",
    "Open project",
    "Write chapters",
    "Audit continuity",
    "Generate report",
    "Compile manuscript",
];
const FIELDS: [&[&str]; 6] = [
    &["New folder", "Author", "Concept", "Style or genre"],
    &["Project folder"],
    &["Chapter count", "Writing direction (optional)"],
    &["Send full project to Savant? Type yes"],
    &["Source folder", "Output file", "Report brief"],
    &["Output file"],
];

fn info(root: &std::path::Path) -> String {
    match project::sources(root, true) {
        Ok(s) => format!(
            "{} chapters   ·   {}",
            project::chapters(&s).count(),
            project::stats(&s)
        ),
        Err(e) => format!("{e}"),
    }
}
pub async fn run(mut root: PathBuf) -> Result<()> {
    ensure!(
        std::io::stdout().is_terminal() && std::io::stdin().is_terminal(),
        "Use canon --help for CLI commands"
    );
    let mut term = ratatui::init();
    let result = async {
        let mut selected = if root.join("canon.toml").exists() {
            2
        } else {
            0
        };
        let mut summary = info(&root);
        let mut fields: Vec<String> = vec![];
        let mut editing = false;
        let mut input = String::new();
        let mut messages = vec!["Choose a project or start a new book.".to_owned()];
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut worker: Option<tokio::task::JoinHandle<Result<()>>> = None;
        loop {
            while let Ok(line) = rx.try_recv() {
                messages.push(line)
            }
            if worker.as_ref().is_some_and(|w| w.is_finished()) {
                let result = worker.take().unwrap().await?;
                while let Ok(line) = rx.try_recv() {
                    messages.push(line)
                }
                messages.push(match result {
                    Ok(()) => "Complete".into(),
                    Err(e) => format!("Error · {e:#}"),
                });
                summary = info(&root);
            }
            let busy = worker.is_some();
            term.draw(|f| {
                let [head, body, foot] = Layout::vertical([
                    Constraint::Length(4),
                    Constraint::Min(5),
                    Constraint::Length(3),
                ])
                .margin(1)
                .areas(f.area());
                let [menu, log] =
                    Layout::horizontal([Constraint::Length(26), Constraint::Min(1)]).areas(body);
                f.render_widget(
                    Paragraph::new(vec![
                        Line::from(vec![
                            " CANON ".black().on_cyan().bold(),
                            format!("   {MODEL}   /   4M context").dark_gray(),
                        ]),
                        Line::from(root.display().to_string()).bold(),
                        Line::from(summary.as_str()).cyan(),
                    ]),
                    head,
                );
                let items = MENU
                    .iter()
                    .enumerate()
                    .map(|(i, name)| {
                        let line = Line::from(format!(" {}  {name} ", i + 1));
                        if i == selected {
                            line.black().on_cyan().bold()
                        } else {
                            line
                        }
                    })
                    .collect::<Vec<_>>();
                f.render_widget(
                    Paragraph::new(items).block(Block::bordered().title(" Studio ")),
                    menu,
                );
                let lines = messages
                    .iter()
                    .skip(
                        messages
                            .len()
                            .saturating_sub(log.height.saturating_sub(2) as usize),
                    )
                    .map(|m| Line::from(m.as_str()))
                    .collect::<Vec<_>>();
                f.render_widget(
                    Paragraph::new(lines).wrap(Wrap { trim: false }).block(
                        Block::bordered().title(if busy { " Working… " } else { " Activity " }),
                    ),
                    log,
                );
                let hint = if editing {
                    format!("{}  ›  {input}▏", FIELDS[selected][fields.len()])
                } else if busy {
                    "Esc cancel   ·   q quit".into()
                } else {
                    "↑ ↓ select   Enter start   Esc back   q quit".into()
                };
                f.render_widget(Paragraph::new(hint).cyan().wrap(Wrap { trim: false }), foot);
            })?;
            if !event::poll(Duration::from_millis(100))? {
                continue;
            }
            let Event::Key(k) = event::read()? else {
                continue;
            };
            if k.kind == KeyEventKind::Release {
                continue;
            }
            if k.code == K::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                break;
            }
            if editing {
                match k.code {
                    K::Esc => {
                        editing = false;
                        input.clear();
                        fields.clear();
                    }
                    K::Backspace => {
                        input.pop();
                    }
                    K::Char(c) => input.push(c),
                    K::Enter => {
                        fields.push(std::mem::take(&mut input));
                        if fields.len() < FIELDS[selected].len() {
                            continue;
                        }
                        editing = false;
                        let v = std::mem::take(&mut fields);
                        let action = (|| -> Result<Option<Job>> {
                            match selected {
                                0 => {
                                    let path = PathBuf::from(&v[0]);
                                    project::init(
                                        &path,
                                        Book {
                                            author: v[1].clone(),
                                            concept: v[2].clone(),
                                            style: v[3].clone(),
                                        },
                                    )?;
                                    root = path;
                                }
                                1 => {
                                    let path = PathBuf::from(&v[0]);
                                    project::book(&path)?;
                                    root = path;
                                }
                                2 => {
                                    return Ok(Some(Job::Write {
                                        chapters: v[0].trim().parse()?,
                                        task: v[1].clone(),
                                    }));
                                }
                                3 => {
                                    ensure!(v[0] == "yes", "Cancelled");
                                    return Ok(Some(Job::Audit));
                                }
                                4 => {
                                    return Ok(Some(Job::Generate {
                                        sources: v[0].clone().into(),
                                        output: v[1].clone().into(),
                                        task: v[2].clone(),
                                    }));
                                }
                                _ => {
                                    return Ok(Some(Job::Compile {
                                        output: v[0].clone().into(),
                                    }));
                                }
                            }
                            Ok(None)
                        })();
                        match action {
                            Ok(None) => {
                                summary = info(&root);
                                messages.push("Project ready".into());
                                selected = 2;
                            }
                            Ok(Some(job)) => {
                                let path = match &job {
                                    Job::Generate { sources, .. } => sources.clone(),
                                    _ => root.clone(),
                                };
                                messages.clear();
                                worker = Some(tokio::spawn(engine::execute(path, job, tx.clone())));
                            }
                            Err(e) => messages.push(format!("Error · {e:#}")),
                        }
                    }
                    _ => {}
                }
            } else {
                match k.code {
                    K::Char('q') => break,
                    K::Esc if busy => {
                        worker.take().unwrap().abort();
                        messages.push("Cancelled".into());
                        summary = info(&root);
                    }
                    _ if busy => {}
                    K::Up => selected = (selected + 5) % 6,
                    K::Down => selected = (selected + 1) % 6,
                    K::Char(c @ '1'..='6') => selected = c as usize - '1' as usize,
                    K::Enter => {
                        editing = true;
                        if selected == 2 {
                            input = "1".into()
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(w) = worker {
            w.abort()
        }
        Ok(())
    }
    .await;
    ratatui::restore();
    result
}
