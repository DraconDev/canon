use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Serialize)]
pub struct Book {
    pub author: String,
    pub style: String,
    pub concept: String,
}
pub fn save(path: &Path, body: &str) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(body.as_bytes())?;
    tmp.persist_noclobber(path).with_context(|| {
        format!(
            "Cannot create {} (existing files are protected)",
            path.display()
        )
    })?;
    Ok(())
}
pub fn replace(path: &Path, body: &str) -> Result<()> {
    let dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(body.as_bytes())?;
    tmp.flush()?;
    std::fs::rename(tmp.path(), path)
        .with_context(|| format!("Cannot replace {}", path.display()))?;
    Ok(())
}
pub fn init(root: &Path, b: Book) -> Result<()> {
    ensure!(!b.concept.trim().is_empty(), "Enter a concept");
    ensure!(
        !root.exists() || fs::read_dir(root)?.next().is_none(),
        "Choose a new or empty directory"
    );
    for d in ["manuscript", "bible", "documents", "reports"] {
        fs::create_dir_all(root.join(d))?;
    }
    save(&root.join("canon.toml"), &toml::to_string_pretty(&b)?)
}
pub fn book(root: &Path) -> Result<Book> {
    Ok(toml::from_str(
        &fs::read_to_string(root.join("canon.toml"))
            .context("Open a Canon project or run canon init first")?,
    )?)
}
#[derive(Serialize, PartialEq)]
pub struct Source {
    pub path: String,
    pub text: String,
}
pub type Sources = Vec<Source>;
fn collect(base: &Path, dir: &Path, out: &mut Sources) -> Result<()> {
    ensure!(
        !dir.is_symlink(),
        "Refusing linked folder {}",
        dir.display()
    );
    for e in fs::read_dir(dir)? {
        let e = e?;
        let p = e.path();
        let kind = e.file_type()?;
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if kind.is_dir() {
            collect(base, &p, out)?;
        } else if kind.is_file()
            && p.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("md") || s.eq_ignore_ascii_case("txt"))
        {
            let text = fs::read_to_string(&p).with_context(|| p.display().to_string())?;
            out.push(Source {
                path: p
                    .strip_prefix(base)?
                    .to_str()
                    .context("Non-UTF8 filename")?
                    .replace(std::path::MAIN_SEPARATOR, "/"),
                text,
            });
        }
    }
    Ok(())
}
pub fn sources(root: &Path, project: bool) -> Result<Sources> {
    let mut out = vec![];
    if project {
        book(root)?;
        out.push(Source {
            path: "canon.toml".into(),
            text: fs::read_to_string(root.join("canon.toml"))?,
        });
        for d in ["bible", "documents", "manuscript"] {
            collect(root, &root.join(d), &mut out)?;
        }
    } else {
        collect(root, root, &mut out)?;
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    ensure!(
        out.iter().any(|s| !s.text.trim().is_empty()),
        "No Markdown or text sources"
    );
    Ok(out)
}
pub fn chapters(s: &[Source]) -> impl Iterator<Item = &Source> {
    s.iter().filter(|f| f.path.starts_with("manuscript/"))
}
pub fn chapter(n: usize) -> PathBuf {
    format!("manuscript/{n:04}.md").into()
}
pub fn stats(s: &[Source]) -> String {
    let chars: usize = s.iter().map(|f| f.text.chars().count()).sum();
    format!(
        "{} files · {} characters · ~{} source tokens (estimate)",
        s.len(),
        chars,
        chars.div_ceil(4)
    )
}
pub fn compile(root: &Path, path: &Path) -> Result<()> {
    let s = sources(root, true)?;
    let parts: Vec<_> = chapters(&s).map(|f| f.text.trim()).collect();
    ensure!(!parts.is_empty(), "No chapters yet");
    save(path, &parts.join("\n\n"))
}
