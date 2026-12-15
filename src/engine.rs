use crate::{
    Job,
    model::{Log, Model    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
},
    project::*,
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
use anyhow::{Context, Result, bail, ensure    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};

pub fn cli_status(root: &Path, message: &str, running: bool, error: Option<&str>, logs: &[String]) {
    let dir = root.join(".canon");
    if fs::create_dir_all(&dir).is_ok() {
        let value = serde_json::json!({
            "pid": std::process::id(),
            "running": running,
            "message": message,
            "logs": logs,
            "error": error,
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
        let _ = replace(&dir.join("cli-status.json"), &value.to_string());
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}

#[derive(Deserialize)]
struct Evidence {
    claim: String,
    path: String,
    quote: String,
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
#[derive(Deserialize)]
struct Conflict {
    issue: String,
    path: String,
    quote: String,
    other_path: String,
    other_quote: String,
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
#[derive(Deserialize)]
struct Review {
    #[serde(default)]
    evidence: Vec<Evidence>,
    #[serde(default)]
    conflicts: Vec<Conflict>,
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn find_closing_fence(s: &str) -> Option<usize> {
    let mut offset = 0;
    for line in s.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            return Some(offset);
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        offset += line.len();
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    s.find("```")
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn extract_json(raw: &str) -> &str {
    let trimmed = raw.trim();
    let mut rest = trimmed;
    while let Some(fence_start) = rest.find("```") {
        let after_fence = &rest[fence_start + 3..];
        let Some(nl) = after_fence.find('\n') else {
            break;
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
        let lang = after_fence[..nl].trim();
        let body_start = &after_fence[nl + 1..];
        if let Some(close) = find_closing_fence(body_start) {
            let block = body_start[..close].trim();
            let is_json_lang = lang.is_empty() || lang.eq_ignore_ascii_case("json");
            if is_json_lang
                && let Some(start) = block.find('{')
                && let Some(end) = block.rfind('    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}')
                && end >= start
            {
                let candidate = &block[start..=end];
                if lang.eq_ignore_ascii_case("json")
                    || serde_json::from_str::<serde_json::Value>(candidate).is_ok()
                {
                    return candidate;
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            let after_close = body_start[close..]
                .find("```")
                .map_or(body_start.len(), |i| close + i + 3);
            rest = &body_start[after_close..];
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
            break;
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    if let Some(start) = trimmed.find('{')
        && let Some(end) = trimmed.rfind('    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}')
        && end >= start
    {
        return &trimmed[start..=end];
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    trimmed
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn parse_review(raw: &str) -> Result<Review> {
    let json = extract_json(raw);
    if let Ok(review) = serde_json::from_str(json) {
        return Ok(review);
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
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
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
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
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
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
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    ensure!(
        !evidence.is_empty() || !conflicts.is_empty(),
        "Review had no evidence or conflicts"
    );
    Ok(Review {
        evidence,
        conflicts,
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
})
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn norm_quote_char(c: char) -> char {
    match c {
        '’' | '‘' => '\'',
        '“' | '”' => '"',
        _ => c,
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn matches_line_wrapped(hay: &str, needle: &str, normalize_quotes: bool) -> bool {
    let norm = |c: char| {
        if normalize_quotes {
            norm_quote_char(c)
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
            c
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
    let mut h = hay.chars().peekable();
    for n in needle.chars().map(norm) {
        if n == ' ' {
            let mut matched_space = false;
            while matches!(h.peek(), Some(' ' | '\t')) {
                h.next();
                matched_space = true;
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            if matches!(h.peek(), Some('\r' | '\n')) {
                if h.peek() == Some(&'\r') {
                    h.next();
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                if h.peek() != Some(&'\n') {
                    return false;
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                h.next();
                while matches!(h.peek(), Some(' ' | '\t')) {
                    h.next();
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                if matches!(h.peek(), Some('\r' | '\n') | None) {
                    return false;
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                matched_space = true;
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            if !matched_space {
                return false;
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else if h.next().map(norm) != Some(n) {
            return false;
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    true
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn find_quote_offset(text: &str, quote: &str) -> Option<usize> {
    let needle = quote.trim();
    if needle.is_empty() {
        return None;
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    if let Some(offset) = text.find(needle) {
        return Some(offset);
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    let first = needle.split(' ').next().filter(|s| !s.is_empty())?;
    if let Some(offset) = text
        .match_indices(first)
        .map(|(offset, _)| offset)
        .find(|&offset| matches_line_wrapped(&text[offset..], needle, false))
    {
        return Some(offset);
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    let first_norm = needle.chars().next().map(norm_quote_char)?;
    text.char_indices()
        .filter(|&(_, ch)| norm_quote_char(ch) == first_norm)
        .map(|(offset, _)| offset)
        .find(|&offset| matches_line_wrapped(&text[offset..], needle, true))
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn cite(s: &[Source], p: &str, q: &str) -> Result<String> {
    let mut p_norm = p;
    while let Some(stripped) = p_norm
        .strip_prefix("./")
        .or_else(|| p_norm.strip_prefix('/'))
    {
        p_norm = stripped;
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    let f = s
        .iter()
        .find(|f| f.path == p)
        .or_else(|| s.iter().find(|f| f.path == p_norm))
        .with_context(|| format!("Unknown source {p    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"))?;
    ensure!(!q.trim().is_empty(), "Empty quotation");
    let offset = find_quote_offset(&f.text, q)
        .with_context(|| format!("Quotation missing from {p    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}: {q    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"))?;
    let line = f.text[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
    Ok(format!(
        "\n\n> {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n\n— `{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}:{line    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}`",
        q.replace('\n', "\n> "),
        f.path
    ))
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
// Index complete sentences from the draft, then scan the originals once.
fn echoes(originals: &[Source], draft: &Source) -> Result<String> {
    let mut phrases: std::collections::HashSet<_> = sentences(&draft.text).collect();
    let mut text = String::new();
    for source in originals {
        for phrase in sentences(&source.text) {
            if phrases.remove(phrase) {
                text += &format!(
                    "\n## Repeated wording{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n",
                    cite(std::slice::from_ref(source), &source.path, phrase)?
                );
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    Ok(text)
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|s| s.split_whitespace().take(6).count() == 6)
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
impl Review {
    fn report(&self, s: &[Source]) -> Result<String> {
        ensure!(
            !self.evidence.is_empty() || !self.conflicts.is_empty(),
            "Review had no evidence"
        );
        let mut out = format!(
            "# Continuity review\n\n{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} possible conflicts. Quotes checked locally. Interpretations by Savant.\n",
            self.conflicts.len()
        );
        for c in &self.conflicts {
            out += &format!(
                "\n## Conflict · {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n",
                c.issue,
                cite(s, &c.path, &c.quote)?,
                cite(s, &c.other_path, &c.other_quote)?
            );
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        for e in &self.evidence {
            out += &format!("\n## {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n", e.claim, cite(s, &e.path, &e.quote)?);
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        Ok(out)
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn fallback_review(s: &[Source], target: &str, reason: &str) -> Result<(String, bool)> {
    let originals = if target.starts_with("new draft ") {
        &s[..s.len().saturating_sub(1)]
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
        s
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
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
        "# Continuity review\n\nModel review fallback enabled after: {reason    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n\n## Literal source evidence\n\n{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}",
        cite(originals, &source.path, quote)?
    );
    Ok((report, false))
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
async fn review(m: &Model, s: &[Source], target: &str) -> Result<(String, bool)> {
    let base_task = format!(
        "Audit {target    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}. Identify contradictions in chronology, voice, identities and rules. For a new draft only flag conflicts introduced by it. Give one or two factual evidence items from original sources, excluding the new draft. Distinguish creative inventions from contradictions. For a conflict provide both passages. Use exact paths and short literal contiguous quotes copied character for character. Keep the JSON concise. Provide at least one evidence item or conflict. Return only JSON with exactly these keys: {{\"evidence\":[{{\"claim\":\"short fact\",\"path\":\"source filename\",\"quote\":\"exact short phrase\"    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}],\"conflicts\":[]    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}. Each conflict requires issue, path, quote, other_path and other_quote strings. Quotes must be on one line. Use [] for absent items."
    );
    let mut task = base_task.clone();
    for i in 0..3 {
        let raw = match m.ask(s, &task).await {
            Ok(raw) => raw,
            Err(e) if i < 2 => {
                task = format!(
                    "{base_task    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} Retry with one concise valid JSON object. Previous review error: {e    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"
                );
                continue;
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            Err(e) if env::var_os("CANON_REVIEW_FALLBACK").is_some() => {
                return fallback_review(s, target, &e.to_string());
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            Err(e) => return Err(e),
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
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
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            Ok((report, !r.conflicts.is_empty()))
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
        match checked {
            Ok(result) => return Ok(result),
            Err(e) if i < 2 => {
                task = format!("{base_task    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} Retry. Correct this citation error: {e    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}");
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            Err(e) if env::var_os("CANON_REVIEW_FALLBACK").is_some() => {
                return fallback_review(s, target, &e.to_string());
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            Err(e) => return Err(e),
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    unreachable!()
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
fn report_path(root: &Path, name: &str) -> PathBuf {
    let dir = root.join("reports");
    (1..)
        .map(|n| dir.join(format!("{name    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}-{n    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}.md")))
        .find(|p| !p.exists())
        .unwrap()
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
pub async fn generate_report(root: PathBuf, task: String, log: Log) -> Result<PathBuf> {
    let sources = sources(&root, true)?;
    let _ = log.send(stats(&sources));
    let model = Model::new(log.clone())?;
    let prompt = format!(
        "Produce a detailed, source-grounded Markdown report from the complete project context. Preserve important exceptions, connect evidence across files, and cite source paths inline. Do not write fiction or a chapter. Task: {task    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"
    );
    let report = model.ask(&sources, &prompt).await?;
    let path = report_path(&root, "report");
    save(&path, &report)?;
    let rel = path.strip_prefix(&root).unwrap_or(&path).to_path_buf();
    let _ = log.send(format!("Saved {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}", path.display()));
    Ok(rel)
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}

pub async fn execute_run(root: PathBuf, job: Job, log: Log) -> Result<Option<PathBuf>> {
    let say = |v: String| {
        let _ = log.send(v);
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
    if let Job::Compile { output     #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} = job {
        compile(&root, &output)?;
        say(format!("Compiled {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}", output.display()));
        return Ok(None);
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    let docs = matches!(job, Job::Generate { ..     #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
    let mut s = sources(&root, !docs)?;
    say(stats(&s));
    if matches!(job, Job::Context) {
        for f in s {
            say(f.path)
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        return Ok(None);
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    let vols = if docs { Vec::new()     #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else { volumes(&root)?     #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
    let m = Model::new(log.clone())?;
    let (count, task, document) = match job {
        Job::Audit => {
            say("Auditing manuscript…".into());
            let target = if vols.is_empty() {
                "the whole manuscript against the bible and documents".to_string()
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
                let labels: Vec<String> = vols
                    .iter()
                    .map(|v| match v.end_chapter {
                        Some(end) => format!("{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} (chapters {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}–{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
})", v.title, v.start_chapter, end),
                        None => format!("{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} (chapters {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}+)", v.title, v.start_chapter),
                        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
})
                    .collect();
                format!(
                    "the whole multi-volume manuscript ({    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}) against the bible and documents, checking cross-volume continuity and callbacks",
                    labels.join("; ")
                )
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
            let (report, _) = review(&m, &s, &target).await?;
            let path = report_path(&root, "audit");
            save(&path, &report)?;
            say(format!("Saved {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}", path.display()));
            let rel = path.strip_prefix(&root).unwrap_or(&path).to_path_buf();
            return Ok(Some(rel));
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        Job::Generate { output, task, ..     #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} => (1, task, Some(output)),
        Job::Write { chapters, task     #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} => (chapters, task, None),
        _ => unreachable!(),
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
    ensure!(count > 0, "Specify one or more chapters");
    let mut last_output = None;
    for i in 1..=count {
        let n = next_chapter_number(&s);
        let rel = chapter(n);
        let path = document.clone().unwrap_or_else(|| root.join(&rel));
        let cert = if docs {
            path.with_extension("review.md")
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
            report_path(&root, &format!("{n:04    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"))
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
        ensure!(
            !path.exists() && !cert.exists() && path != cert,
            "Output or certificate already exists"
        );
        let volume_note = if docs || vols.is_empty() {
            String::new()
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
            vols.iter()
                .find(|v| n >= v.start_chapter && v.end_chapter.is_none_or(|e| n <= e))
                .map(|v| {
                    if v.subtitle.trim().is_empty() {
                        format!(" Active volume: {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}.", v.title.trim())
                        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
                        format!(
                            " Active volume: {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} — {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}.",
                            v.title.trim(),
                            v.subtitle.trim()
                        )
                        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
})
                .unwrap_or_default()
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
        let base_prompt = if docs {
            format!(
                "Write a detailed Markdown report. Cite paths inline, reconcile exceptions and preserve specific details. {task    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"
            )
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
            format!(
                "Write ONLY chapter {n    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} (installment {i    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} of {count    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} requested this run).{volume_note    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} Do not include subsequent chapters. Follow canon.toml, outline and style. Plan the next scene, advance the plot, pay off earlier details naturally. Return only finished Markdown with chapter heading. {task    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"
            )
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
        let mut prompt = base_prompt.clone();
        say(stats(&s));
        say(format!("Drafting {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} ({i    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}/{count    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
})", path.display()));
        let target = if docs {
            "NEW_DRAFT"
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
            rel.to_str().unwrap()
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
        for attempt in 0..3 {
            let draft = m.ask(&s, &prompt).await?;
            say("Checking continuity and quotations…".into());
            s.push(Source {
                path: target.into(),
                text: draft,
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
            let (report, conflict) = review(&m, &s, &format!("new draft {target    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}")).await?;
            let file = s.pop().unwrap();
            if conflict {
                if attempt < 2 {
                    say("Revising conflicts…".into());
                    prompt = format!(
                        "{base_prompt    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\nRevise this draft:\n{    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\nResolve these issues:\n{report    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}",
                        file.text
                    );
                    continue;
                    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
                save(&cert, &report)?;
                bail!("Unresolved conflicts. See {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}", cert.display());
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
            ensure!(
                sources(&root, !docs)? == s,
                "Sources changed while writing. Run again."
            );
            save(&cert, &report)?;
            save(&path, &file.text)?;
            say(format!("Saved {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} and {    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}", path.display(), cert.display()));
            last_output = Some(if docs {
                document.clone().unwrap()
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
} else {
                rel.clone()
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
});
            s.push(file);
            s.sort_by(|a, b| a.path.cmp(&b.path));
            break;
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    Ok(last_output)
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}

pub async fn execute(root: PathBuf, job: Job, log: Log) -> Result<()> {
    execute_run(root, job, log).await.map(|_| ())
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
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
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
};
        assert!(
            echoes(&originals, &draft)
                .unwrap()
                .contains("manuscript/0001.md:3")
        );
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn literal_evidence_only() {
        let files = [
            Source {
                path: "a".into(),
                text: "α\nprecise detail".into(),
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
},
            Source {
                path: "gutenberg".into(),
                text: "line1\r\n“Take nothing on its looks; take\r\neverything on evidence.”\r\n\r\nnext paragraph".into(),
                #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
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
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn reject_unverified_conflict() {
        let r:Review=serde_json::from_str(r#"{"evidence":[],"conflicts":[{"issue":"time","path":"a","quote":"day","other_path":"b","other_quote":"night"    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}]    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}"#).unwrap();
        let files = [Source {
            path: "a".into(),
            text: "day".into(),
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}];
        assert!(r.report(&files).is_err());
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn parses_fenced_review_json() {
        let raw = "```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}],\"conflicts\":[]    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n```";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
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
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn parses_fenced_json_with_trailing_braces_and_default_conflicts() {
        let raw = "Here is the audit:\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}]    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n```\nNote: {unrelated trailing braces    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let plain_fence = "```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}]    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}\n```\nTrailing {braces    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}";
        let review2 = parse_review(plain_fence).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn typographic_quotes_and_multibyte_utf8_offsets() {
        let text = "αβγ\n“Don’t look—‘wait’,\nhe said.”\r\n\r\nNext paragraph.";
        let files = [Source {
            path: "manuscript/0001.md".into(),
            text: text.into(),
            #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}];
        let q = "  \"Don't look—'wait', he said.\"  ";
        let offset = find_quote_offset(text, q).unwrap();
        assert!(text.is_char_boundary(offset));
        assert!(text[offset..].starts_with('“'));

        let cited = cite(&files, "./manuscript/0001.md", q).unwrap();
        assert!(cited.contains("`manuscript/0001.md:2`"));

        let cited_slash = cite(&files, "/manuscript/0001.md", "Next paragraph.").unwrap();
        assert!(cited_slash.contains("`manuscript/0001.md:5`"));

        // Case mismatch and cross-paragraph breaks still fail
        assert!(cite(&files, "manuscript/0001.md", "\"don't look—'wait', he said.\"").is_err());
        assert!(cite(&files, "manuscript/0001.md", "he said.\" Next paragraph.").is_err());
        #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
    #[test]
    fn skips_indented_non_json_fence_with_unicode_whitespace() {
        let raw = "```txt\nhello\n\u{2003}\u{2003}```\n\n```json\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}],\"conflicts\":[]}\n```\n{trailing}";
        let review = parse_review(raw).unwrap();
        assert_eq!(review.evidence.len(), 1);
        assert!(review.conflicts.is_empty());

        let raw_unfenced = "```md\nnote\n\u{2003}```\n{\"evidence\":[{\"claim\":\"ok\",\"path\":\"a\",\"quote\":\"day\"}]}";
        let review2 = parse_review(raw_unfenced).unwrap();
        assert_eq!(review2.evidence.len(), 1);
        assert!(review2.conflicts.is_empty());
    }
}
