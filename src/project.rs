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
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Volume {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub start_chapter: usize,
    #[serde(default)]
    pub end_chapter: Option<usize>,
}
#[derive(Deserialize, Default)]
struct CanonMeta {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    volumes: Vec<Volume>,
}
fn read_canon_toml(root: &Path) -> Result<String> {
    let path = root.join("canon.toml");
    ensure!(!path.is_symlink(), "Linked canon.toml is unavailable");
    fs::read_to_string(&path).context("Open a Canon project or run canon init first")
}
pub fn save(path: &Path, body: &str) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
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
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(body.as_bytes())?;
    tmp.flush()?;
    tmp.persist(path)
        .map_err(|e| anyhow::Error::from(e.error))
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
    Ok(toml::from_str(&read_canon_toml(root)?)?)
}
pub fn volumes(root: &Path) -> Result<Vec<Volume>> {
    let raw = read_canon_toml(root)?;
    let meta: CanonMeta = toml::from_str(&raw)?;
    let mut prev_end: Option<usize> = None;
    let mut had_open_end = false;
    for vol in &meta.volumes {
        ensure!(!vol.title.trim().is_empty(), "Volume title cannot be empty");
        ensure!(vol.start_chapter >= 1, "Volume start_chapter must be >= 1");
        ensure!(
            vol.end_chapter.is_none_or(|e| e >= vol.start_chapter),
            "Volume end_chapter must be >= start_chapter"
        );
        ensure!(!had_open_end, "Only the final volume may omit end_chapter");
        if let Some(pe) = prev_end {
            ensure!(
                vol.start_chapter > pe,
                "Volumes must be strictly ordered and non-overlapping"
            );
        }
        prev_end = vol.end_chapter;
        if vol.end_chapter.is_none() {
            had_open_end = true;
        }
    }
    Ok(meta.volumes)
}
pub fn title(root: &Path) -> Result<String> {
    let raw = read_canon_toml(root)?;
    let meta: CanonMeta = toml::from_str(&raw)?;
    let book: Book = toml::from_str(&raw)?;
    let candidate = meta
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            book.concept
                .split('.')
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("Untitled");
    Ok(candidate.chars().take(100).collect())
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
