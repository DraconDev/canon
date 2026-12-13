mod project; mod model;
use anyhow::{Result,Context,ensure};
use clap::{Parser,Subcommand};
use std::{path::{Path,PathBuf},fs};
use project::{Book,Source};
use tokio::sync::mpsc;

#[derive(Parser)]
#[command(name="canon",version,about="An autonomous full-context book and document writer")]
struct Cli { #[command(subcommand)] command:Option<Command> }
#[derive(Subcommand)]
enum Command {
 Init{path:PathBuf,#[arg(long,default_value="anon")] author:String,#[arg(long,default_value="")] concept:String,#[arg(long,default_value="")] style:String},
 Context{path:PathBuf},
 Write{path:PathBuf,#[arg(long)] task:Option<String>,#[arg(long)] output:Option<PathBuf>},
 Audit{path:PathBuf,#[arg(long)] output:Option<PathBuf>},
 Compile{path:PathBuf,#[arg(short,long)] output:PathBuf},
 Tui{path:Option<PathBuf>},
}
#[tokio::main]
async fn main()->Result<()> {let cli=Cli::parse();match cli.command.unwrap_or(Command::Tui{path:None}) {
Command::Init{path,author,concept,style}=>{project::init(&path,Book{author,style,concept})?;println!("Created Canon project at {}",path.display());}
Command::Context{path}=>{let s=project::sources(&path,true)?;println!("{}",project::stats(&s));for f in s{println!("  {:>8} {}",f.text.chars().count(),f.path)}}
Command::Compile{path,output}=>{project::compile(&path,&output)?;println!("Compiled manuscript to {}",output.display());}
Command::Write{path,task,output}=>run(path,task.unwrap_or_else(||"Write the next chapter. Return only the chapter prose.".into()),output,false).await?,
Command::Audit{path,output}=>run(path,"Audit every factual claim and continuity constraint. Return strict JSON with evidence and conflicts.".into(),output,true).await?,
Command::Tui{path}=>tui(path.unwrap_or_else(||PathBuf::from("."))).await?,
};Ok(())}
async fn run(path:PathBuf,task:String,output:Option<PathBuf>,review:bool)->Result<()>{
 let s=project::sources(&path,true)?;println!("Canon context: {}",project::stats(&s));let(tx,mut rx)=mpsc::unbounded_channel();let model=model::Model::new(tx)?;let pump=tokio::spawn(async move{while let Some(m)=rx.recv().await{eprintln!("  {m}")}});
 let answer=model.ask(&s,&task,review).await?;pump.abort();
 if let Some(p)=output {project::save(&p,&answer)?;println!("Saved {}",p.display())} else {println!("\n{answer}")}
 Ok(())
}
async fn tui(path:PathBuf)->Result<()>{
 use crossterm::{execute,terminal::{enable_raw_mode,disable_raw_mode,EnterAlternateScreen,LeaveAlternateScreen},event::{self,Event,KeyCode}};
 use ratatui::{backend::CrosstermBackend,Terminal,widgets::{Block,Borders,Paragraph},layout::{Layout,Constraint,Direction}};
 enable_raw_mode()?;let mut out=std::io::stdout();execute!(out,EnterAlternateScreen)?;let mut term=Terminal::new(CrosstermBackend::new(out))?;
 let mut message=String::from("C Canon project  ·  W write next chapter  ·  A audit  ·  Q quit");
 loop {term.draw(|f|{let chunks=Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3),Constraint::Min(1)].as_ref()).split(f.area());f.render_widget(Paragraph::new("CANON  ·  whole-context author"),chunks[0]);f.render_widget(Paragraph::new(message.clone()).block(Block::default().borders(Borders::ALL).title(path.display().to_string())),chunks[1]);})?;
 if event::poll(std::time::Duration::from_millis(100))? {if let Event::Key(k)=event::read()?{match k.code{KeyCode::Char('q')|KeyCode::Esc=>break,KeyCode::Char('c')=>{message=project::stats(&project::sources(&path,true)?);},KeyCode::Char('w')=>{message="Writing… use CLI for output selection".into();let _=run(path.clone(),"Write the next chapter. Return only the chapter prose.".into(),None,false).await;message="Draft complete. Press C for context stats.".into();},KeyCode::Char('a')=>{message="Auditing…".into();let _=run(path.clone(),"Audit every factual claim and continuity constraint. Return strict JSON with evidence and conflicts.".into(),None,true).await;message="Audit complete.".into();},_=>{}}}}}
 disable_raw_mode()?;execute!(term.backend_mut(),LeaveAlternateScreen)?;term.show_cursor()?;Ok(())
}
