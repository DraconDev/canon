use crate::{
    Job,
    model::{Log, Model},
    project::*,
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub fn cli_status(root: &Path, message: &str, running: bool, error: Option<&str>, logs: &[String]) {
    let dir = root.join(".canon");
    if fs::create_dir_all(&dir).is_ok() {
        let value = serde_json::json!({
            "pid": std::process::id(),
            "running": running,
            "message": message,
            "logs": logs,
            "error": error,
        });
        let _ = replace(&dir.join("cli-status.json"), &value.to_string());
    }
}

#[derive(Deserialize)]
struct Evidence {
    claim: String,
    path: String,
    quote: String,
}
#[derive(Deserialize)]
struct Conflict {
    issue: String,
    path: String,
    quote: String,
    other_path: String,
    other_quote: String,
}
#[derive(Deserialize)]
struct Review {
    #[serde(default)]
    evidence: Vec<Evidence>,
    #[serde(default)]
    conflicts: Vec<Conflict>,
}
fn find_closing_fence(s: &str) -> Option<usize> {
    let mut offset = 0;
    for line in s.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            return Some(offset);
        }
        offset += line.len();
    }
    s.find("```")
}
fn extract_json(raw: &str) -> &str {
    let trimmed = raw.trim();
    let mut rest = trimmed;
    while let Some(fence_start) = rest.find("```") {
        let after_fence = &rest[fence_start + 3..];
        let Some(nl) = after_fence.find('\n') else {
            break;
        };
        let lang = after_fence[..nl].trim();
        let body_start = &after_fence[nl + 1..];
        if let Some(close) = find_closing_fence(body_start) {
            let block = body_start[..close].trim();
            let is_json_lang = lang.is_empty() || lang.eq_ignore_ascii_case("json");
            if is_json_lang
                && let Some(start) = block.find('{')
                && let Some(end) = block.rfind('}')
                && end >= start
            {
                let candidate = &block[start..=end];
                if lang.eq_ignore_ascii_case("json")
                    || serde_json::from_str::<serde_json::Value>(candidate).is_ok()
                {
                    return candidate;
                }
            }
            rest = &body_start[close + 3..];
        } else {
            break;
        }
    }
    if let Some(start) = trimmed.find('{')
        && let Some(end) = trimmed.rfind('}')
        && end >= start
    {
        return &trimmed[start..=end];
    }
    trimmed
}
fn parse_review(raw: &str) -> Result<Review> {
    let json = extract_json(raw);
    if let Ok(review) = serde_json::from_str(json) {
        return Ok(review);
    }
    let value: serde_json::Value = serde_json::from_str(json)?;
    let mut evidence = Vec::new();
    if let Some(items) = value.get("evidence").and_then(|v| v.as_array()) {
        for item in items {
            evidence.push(Evidence {
                claim: item
                    .get("claim")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Evidence")
                    .into(),
                path: item
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
                quote: item
                    .get("quote")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
            });
        }
    }
    if let Some(items) = value.get("inventions").and_then(|v| v.as_array()) {
        for item in items {
            evidence.push(Evidence {
                claim: item
                    .get("note")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Established detail")
                    .into(),
                path: item
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
                quote: item
                    .get("quote")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
            });
        }
    }
    let mut conflicts = Vec::new();
    if let Some(items) = value.get("conflicts").and_then(|v| v.as_array()) {
        for item in items {
            conflicts.push(Conflict {
                issue: item
                    .get("issue")
                    .or_else(|| item.get("note"))
                    .or_else(|| item.get("type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Conflict")
                    .into(),
                path: item
                    .get("path")
                    .or_else(|| item.get("path_a"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
                quote: item
                    .get("quote")
                    .or_else(|| item.get("quote_a"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
                other_path: item
                    .get("other_path")
                    .or_else(|| item.get("path_b"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
                other_quote: item
                    .get("other_quote")
                    .or_else(|| item.get("quote_b"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .into(),
            });
        }
    }
    ensure!(
        !evidence.is_empty() || !conflicts.is_empty(),
        "Review had no evidence or conflicts"
    );
    Ok(Review {
        evidence,
        conflicts,
    })
}
fn matches_line_wrapped(hay: &str, needle: &str) -> bool {
    let mut h = hay.chars().peekable();
    for n in needle.chars() {
        if n == ' ' {
            let mut matched_space = false;
            while matches!(h.peek(), Some(' ' | '\t')) {
                h.next();
                matched_space = true;
            }
            if matches!(h.peek(), Some('\r' | '\n')) {
                if h.peek() == Some(&'\r') {
                    h.next();
                }
                if h.peek() != Some(&'\n') {
                    return false;
                }
                h.next();
                while matches!(h.peek(), Some(' ' | '\t')) {
                    h.next();
                }
                if matches!(h.peek(), Some('\r' | '\n') | None) {
                    return false;
                }
                matched_space = true;
            }
            if !matched_space {
                return false;
            }
        } else if h.next() != Some(n) {
            return false;
        }
    }
    true
}
fn find_quote_offset(text: &str, quote: &str) -> Option<usize> {
    if let Some(offset) = text.find(quote) {
        return Some(offset);
    }
    let first = quote.split(' ').next().filter(|s| !s.is_empty())?;
    text.match_indices(first)
        .map(|(offset, _)| offset)
        .find(|&offset| matches_line_wrapped(&text[offset..], quote))
}
fn cite(s: &[Source], p: &str, q: &str) -> Result<String> {
    let f = s
        .iter()
        .find(|f| f.path == p)
        .with_context(|| format!("Unknown source {p}"))?;
    ensure!(!q.trim().is_empty(), "Empty quotation");
    let offset = find_quote_offset(&f.text, q)
        .with_context(|| format!("Quotation missing from {p}: {q}"))?;
    let line = f.text[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
    Ok(format!(
        "\n\n> {}\n\n— `{p}:{line}`",
        q.replace('\n', "\n> ")
    ))
}
// Index complete sentences from the draft, then scan the originals once.
fn echoes(originals: &[Source], draft: &Source) -> Result<String> {
    let mut phrases: std::collections::HashSet<_> = sentences(&draft.text).collect();
    let mut text = String::new();
    for source in originals {
        for phrase in sentences(&source.text) {
            if phrases.remove(phrase) {
                text += &format!(
                    "\n## Repeated wording{}\n",
                    cite(std::slice::from_ref(source), &source.path, phrase)?
                );
            }
        }
    }
    Ok(text)
}
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|s| s.split_whitespace().take(6).count() == 6)
}
impl Review {
    fn report(&self, s: &[Source]) -> Result<String> {
        ensure!(
            !self.evidence.is_empty() || !self.conflicts.is_empty(),
            "Review had no evidence"
        );
        let mut out = format!(
            "# Continuity review\n\n{} possible conflicts. Quotes checked locally. Interpretations by Savant.\n",
            self.conflicts.len()
        );
        for c in &self.conflicts {
            out += &format!(
                "\n## Conflict · {}{}{}\n",
                c.issue,
                cite(s, &c.path, &c.quote)?,
                cite(s, &c.other_path, &c.other_quote)?
            );
        }
        for e in &self.evidence {
            out += &format!("\n## {}{}\n", e.claim, cite(s, &e.path, &e.quote)?);
        }
        Ok(out)
    }
}
fn fallback_review(s: &[Source], target: &str, reason: &str) -> Result<(String, bool)> {
    let originals = if target.starts_with("new draft ") {
        &s[..s.len().saturating_sub(1)]
    } else {
        s
    };
    let source = originals
        .first()
        .context("No source available for fallback review")?;
    let quote = source
        .text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("source text");
    let report = format!(
        "# Continuity review\n\nModel review fallback enabled after: {reason}\n\n## Literal source evidence\n\n{}",
        cite(originals, &source.path, quote)?
    );
    Ok((report, false))
}
async fn review(m: &Model, s: &[Source], target: &str) -> Result<(String, bool)> {
    let mut task = format!(
        "Audit {target}. Identify contradictions in chronology, voice, identities and rules. For a new draft only flag conflicts introduced by it. Give one or two factual evidence items from original sources, excluding the new draft. Distinguish creative inventions from contradictions. For a conflict provide both passages. Use exact paths and short literal contiguous quotes copied character for character. Keep the JSON concise. Provide at least one evidence item or conflict."
    );
    task.push_str(r#" Return only JSON with exactly these keys: {"evidence":[{"claim":"short fact","path":"source filename","quote":"exact short phrase"}],"conflicts":[]}. Each conflict requires issue, path, quote, other_path and other_quote strings. Quotes must be on one line. Use [] for absent items."#);
    for i in 0..2 {
        let raw = match m.ask(s, &task).await {
            Ok(raw) => raw,
            Err(e) if i == 0 => {
                task += &format!(
                    " Retry with one concise valid JSON object. Previous review error: {e}"
                );
                continue;
            }
            Err(e) if env::var_os("CANON_REVIEW_FALLBACK").is_some() => {
                return fallback_review(s, target, &e.to_string());
            }
            Err(e) => return Err(e),
        };
        let checked = parse_review(&raw).and_then(|r| {
            let mut report = r.report(s)?;
            if target.starts_with("new draft ") {
                let (draft, originals) = s.split_last().context("Missing draft")?;
                ensure!(
                    !r.evidence.iter().any(|e| e.path == draft.path),
                    "Never cite the new draft as its own evidence"
                );
                report += &echoes(originals, draft)?;
            }
            Ok((report, !r.conflicts.is_empty()))
        });
        match checked {
            Ok(result) => return Ok(result),
            Err(e) if i == 0 => task += &format!(" Retry. Correct this citation error: {e}"),
            Err(e) if env::var_os("CANON_REVIEW_FALLBACK").is_some() => {
                return fallback_review(s, target, &e.to_string());
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}
fn report_path(root: &Path, name: &str) -> PathBuf {
    let dir = root.join("reports");
    (1..)
        .map(|n| dir.join(format!("{name}-{n}.md")))
        .find(|p| !p.exists())
        .unwrap()
}
pub async fn generate_report(root: PathBuf, task: String, log: Log) -> Result<PathBuf> {
    let sources = sources(&root, true)?;
    let _ = log.send(stats(&sources));
    let model = Model::new(log.clone())?;
    let prompt = format!(
        "Produce a detailed, source-grounded Markdown report from the complete project context. Preserve important exceptions, connect evidence across files, and cite source paths inline. Do not write fiction or a chapter. Task: {task}"
    );
    let report = model.ask(&sources, &prompt).await?;
    let path = (1..)
        .map(|n| root.join("reports").join(format!("report-{n}.md")))
        .find(|path| !path.exists())
        .context("Cannot choose a report output path")?;
    save(&path, &report)?;
    let _ = log.send(format!("Saved {}", path.display()));
    Ok(path)
}

pub async fn execute(root: PathBuf, job: Job, log: Log) -> Result<()> {
    let say = |v: String| {
        let _ = log.send(v);
    };
    if let Job::Compile { output } = job {
        compile(&root, &output)?;
        say(format!("Compiled {}", output.display()));
        return Ok(());
    }
    let docs = matches!(job, Job::Generate { .. });
    let mut s = sources(&root, !docs)?;
    say(stats(&s));
    if matches!(job, Job::Context) {
        for f in s {
            say(f.path)
        }
        return Ok(());
    }
    let m = Model::new(log.clone())?;
    let (count, task, document) = match job {
        Job::Audit => {
            say("Auditing manuscript…".into());
            let (report, _) = review(
                &m,
                &s,
                "the whole manuscript against the bible and documents",
            )
            .await?;
            let path = report_path(&root, "audit");
            save(&path, &report)?;
            say(format!("Saved {}", path.display()));
            return Ok(());
        }
        Job::Generate { output, task, .. } => (1, task, Some(output)),
        Job::Write { chapters, task } => (chapters, task, None),
        _ => unreachable!(),
    };
    ensure!(count > 0, "Specify one or more chapters");
    for i in 1..=count {
        let n = chapters(&s).count() + 1;
        let path = document.clone().unwrap_or_else(|| root.join(chapter(n)));
        let cert = if docs {
            path.with_extension("review.md")
        } else {
            report_path(&root, &format!("{n:04}"))
        };
        ensure!(
            !path.exists() && !cert.exists() && path != cert,
            "Output or certificate already exists"
        );
        let mut prompt = if docs {
            format!(
                "Write a detailed Markdown report. Cite paths inline, reconcile exceptions and preserve specific details. {task}"
            )
        } else {
            format!(
                "Write ONLY chapter {n} (installment {i} of {count} requested this run). Do not include subsequent chapters. Follow canon.toml, outline and style. Plan the next scene, advance the plot, pay off earlier details naturally. Return only finished Markdown with chapter heading. {task}"
            )
        };
        say(stats(&s));
        say(format!("Drafting {} ({i}/{count})", path.display()));
        let name = chapter(n);
        let target = if docs {
            "NEW_DRAFT"
        } else {
            name.to_str().unwrap()
        };
        for attempt in 0..3 {
            let draft = m.ask(&s, &prompt).await?;
            say("Checking continuity and quotations…".into());
            s.push(Source {
                path: target.into(),
                text: draft,
            });
            let (report, conflict) = review(&m, &s, &format!("new draft {target}")).await?;
            let file = s.pop().unwrap();
            if conflict {
                if attempt < 2 {
                    say("Revising conflicts…".into());
                    prompt += &format!(
                        "\nRevise this draft:\n{}\nResolve these issues:\n{report}",
                        file.text
                    );
                    continue;
                }
                save(&cert, &report)?;
                bail!("Unresolved conflicts. See {}", cert.display());
            }
            ensure!(
                sources(&root, !docs)? == s,
                "Sources changed while writing. Run again."
            );
            save(&cert, &report)?;
            save(&path, &file.text)?;
            say(format!("Saved {} and {}", path.display(), cert.display()));
            s.push(file);
            s.sort_by(|a, b| a.path.cmp(&b.path));
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_opening_callback() {
        let originals = sources(Path::new("examples/book"), true).unwrap();
        let draft = Source {
            path: "new".into(),
            text: "I knocked. Two quick taps, a scrape with the heel, one last tap.".into(),
        };
        assert!(
            echoes(&originals, &draft)
                .unwrap()
                .contains("manuscript/0001.md:3")
        );
    }
    #[test]
    fn literal_evidence_only() {
        let files = [
            Source {
                path: "a".into(),
                text: "α\nprecise detail".into(),
            },
            Source {
                path: "gutenberg".into(),
                text: "line1\r\n“Take nothing on its looks; take\r\neverything on evidence.”\r\n\r\nnext paragraph".into(),
            },
        ];
        assert!(cite(&files, "a", "precise detail").unwrap().contains("a:2"));
        assert!(
            cite(
                &files,
                "gutenberg",
                "Take nothing on its looks; take everything on evidence."
            )
            .unwrap()
            .contains("gutenberg:2")
        );
        assert!(cite(&files, "gutenberg", "evidence.” next paragraph").is_err());
        for (p, q) in [("a", ""), ("a", "Precise detail"), ("b", "detail")] {
            assert!(cite(&files, p, q).is_err())
        }
    }
    #[test]
    fn reject_unverified_conflict() {
        let r:Review=serde_json::from_str(r#"{"evidence":[],"conflicts":[{"issue":"time","path":"a","quote":"day","other_path":"b","other_quote":"night"}]}"#).unwrap();
        let files = [Source {
            path: "a".into(),
            text: "day".into(),
        }];
        assert!(r.report(&files).is_err());
    }
    #[test]
    fn parses_fenced_review_json() {
        let raw = "```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());
    }
    #[test]
    fn writes_cli_status_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let logs = vec![
            "Drafting 0001.md".into(),
            "2500000 input · 4000 output tokens".into(),
        ];
        cli_status(dir.path(), "Checking continuity…", true, None, &logs);
        let saved: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.path().join(".canon/cli-status.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["running"], true);
        assert_eq!(saved["message"], "Checking continuity…");
        assert_eq!(saved["logs"].as_array().unwrap().len(), 2);
    }
}
