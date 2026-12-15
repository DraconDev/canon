use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::test]
async fn persistent_editor() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("book");
    let index = dir.path().join("index.html");
    let binary = env!("CARGO_BIN_EXE_canon");
    assert!(
        Command::new(binary)
            .arg("init")
            .arg(&root)
            .args(["--concept", "Fog"])
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join("manuscript/0001.md"), "original").unwrap();
    fs::write(root.join("reports/test.md"), "review").unwrap();
    let mut server = Server(
        Command::new(binary)
            .arg("-p")
            .arg(&root)
            .args(["serve", "--port", "0"])
            .env("CANON_DEV_INDEX", &index)
            .env("SUBQ_API_KEY", "")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let line = BufReader::new(server.0.stdout.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let url = line.split_whitespace().last().unwrap();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for html in ["one", "two"] {
        fs::write(&index, html).unwrap();
        assert_eq!(
            client.get(url).send().await.unwrap().text().await.unwrap(),
            html
        );
    }
    let save = |path: &str| {
        client
            .post(format!("{url}/api/save"))
            .json(&json!({"path":path,"text":"edited"}))
    };
    let path = "manuscript/0001.md";
    assert_eq!(save(path).send().await.unwrap().status(), 403);
    assert_eq!(
        save(path)
            .header("x-canon-request", "1")
            .header("origin", "http://example.org")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    for name in ["reports/test.md", "canon.toml", "../index.html"] {
        assert_eq!(
            save(name)
                .header("x-canon-request", "1")
                .send()
                .await
                .unwrap()
                .status(),
            400
        );
    }
    assert_eq!(
        save(path)
            .header("x-canon-request", "1")
            .header("origin", url)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    let data: Value = client
        .get(format!("{url}/api/file?path={path}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(data["text"], "edited");
    assert_eq!(fs::read_to_string(root.join(path)).unwrap(), "edited");

    let activity_dir = root.join(".canon");
    fs::create_dir_all(&activity_dir).unwrap();
    fs::write(
        activity_dir.join("cli-status.json"),
        json!({"pid": 999_999_999u64, "running": true, "message": "Drafting", "logs": ["Drafting"]})
            .to_string(),
    )
    .unwrap();
    let activity: Value = client
        .get(format!("{url}/api/activity"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(activity["running"], false);
}

async fn spawn_server(root: &std::path::Path) -> (Server, String, reqwest::Client) {
    let binary = env!("CARGO_BIN_EXE_canon");
    let mut server = Server(
        Command::new(binary)
            .arg("-p")
            .arg(root)
            .args(["serve", "--port", "0"])
            .env("SUBQ_API_KEY", "")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let line = BufReader::new(server.0.stdout.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let url = line.split_whitespace().last().unwrap().to_string();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    (server, url, client)
}

#[tokio::test]
async fn runs_history_and_dead_pid_reconciliation() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("book");
    let binary = env!("CARGO_BIN_EXE_canon");
    assert!(
        Command::new(binary)
            .arg("init")
            .arg(&root)
            .args(["--concept", "Archive"])
            .status()
            .unwrap()
            .success()
    );

    let runs_dir = root.join(".canon/runs");
    fs::create_dir_all(&runs_dir).unwrap();
    fs::write(
        runs_dir.join("999999999-1000.json"),
        json!({
            "id": "999999999-1000",
            "kind": "write",
            "task": "Draft ch 1",
            "status": "running",
            "logs": ["Drafting…"],
            "output": null,
            "error": null,
            "pid": 999_999_999u32,
            "created_at": 1000u64,
            "updated_at": 1000u64
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        runs_dir.join("legacy-2000.json"),
        json!({
            "id": "legacy-2000",
            "kind": "audit",
            "task": "",
            "status": "queued",
            "logs": [],
            "output": null,
            "error": null,
            "created_at": 2000u64,
            "updated_at": 2000u64
        })
        .to_string(),
    )
    .unwrap();

    for i in 1..=20u64 {
        let ts = 3000 + i * 100;
        let id = format!("1-{ts}");
        fs::write(
            runs_dir.join(format!("{id}.json")),
            json!({
                "id": id,
                "kind": "write",
                "task": format!("Chapter {i}"),
                "status": "completed",
                "logs": ["Done"],
                "output": "manuscript/0001.md",
                "error": null,
                "pid": 1u32,
                "created_at": ts,
                "updated_at": ts
            })
            .to_string(),
        )
        .unwrap();
    }

    let (_server, url, client) = spawn_server(&root).await;

    let runs: Vec<Value> = client
        .get(format!("{url}/api/runs"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(runs.len(), 20);
    assert_eq!(runs[0]["id"], "1-5000");
    assert_eq!(runs[19]["id"], "1-3100");

    let orphan1: Value = client
        .get(format!("{url}/api/run/999999999-1000"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(orphan1["status"], "failed");
    assert_eq!(orphan1["error"], "Interrupted by server restart");

    let persisted1: Value =
        serde_json::from_str(&fs::read_to_string(runs_dir.join("999999999-1000.json")).unwrap())
            .unwrap();
    assert_eq!(persisted1["status"], "failed");
    assert_eq!(persisted1["error"], "Interrupted by server restart");

    let persisted2: Value =
        serde_json::from_str(&fs::read_to_string(runs_dir.join("legacy-2000.json")).unwrap())
            .unwrap();
    assert_eq!(persisted2["status"], "failed");
    assert_eq!(persisted2["error"], "Interrupted by server restart");
}

#[tokio::test]
async fn volumes_project_and_brief_preserves_volumes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("book");
    let binary = env!("CARGO_BIN_EXE_canon");
    assert!(
        Command::new(binary)
            .arg("init")
            .arg(&root)
            .args(["--concept", "Original concept."])
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join("manuscript/0001.md"), "# Chapter 1\n\nBody").unwrap();
    let toml_path = root.join("canon.toml");
    let mut cfg = fs::read_to_string(&toml_path).unwrap();
    cfg.push_str(
        r#"
[[volumes]]
title = "Volume I: Dawn"
subtitle = "Early cases"
start_chapter = 1
end_chapter = 10

[[volumes]]
title = "Volume II: Dusk"
start_chapter = 11
"#,
    );
    fs::write(&toml_path, cfg).unwrap();

    let (_server, url, client) = spawn_server(&root).await;

    let proj: Value = client
        .get(format!("{url}/api/project"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let vols = proj["volumes"].as_array().unwrap();
    assert_eq!(vols.len(), 2);
    assert_eq!(vols[0]["title"], "Volume I: Dawn");
    assert_eq!(vols[0]["subtitle"], "Early cases");
    assert_eq!(vols[0]["start_chapter"], 1);
    assert_eq!(vols[0]["end_chapter"], 10);
    assert_eq!(vols[1]["title"], "Volume II: Dusk");
    assert_eq!(vols[1]["start_chapter"], 11);
    assert!(vols[1]["end_chapter"].is_null());

    let res = client
        .post(format!("{url}/api/brief"))
        .header("x-canon-request", "1")
        .json(&json!({
            "title": "Updated Series",
            "author": "A. Writer",
            "concept": "New premise.",
            "style": "Measured"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    let proj_after: Value = client
        .get(format!("{url}/api/project"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(proj_after["title"], "Updated Series");
    assert_eq!(proj_after["volumes"].as_array().unwrap().len(), 2);
    assert_eq!(proj_after["volumes"][0]["title"], "Volume I: Dawn");
}

#[tokio::test]
async fn files_numeric_report_sorting_and_headings() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("book");
    let binary = env!("CARGO_BIN_EXE_canon");
    assert!(
        Command::new(binary)
            .arg("init")
            .arg(&root)
            .args(["--concept", "Sorting"])
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join("manuscript/0009.md"), "# Nine\n\nText").unwrap();
    fs::write(root.join("reports/0009-10.md"), "# Report Ten\n\nBody").unwrap();
    fs::write(
        root.join("reports/0009-2.md"),
        "# Continuity review\n\nBody",
    )
    .unwrap();
    fs::write(root.join("reports/0009-1.md"), "# Report One\n\nBody").unwrap();
    fs::write(root.join("reports/audit-1.md"), "# Audit Summary\n\nBody").unwrap();

    let (_server, url, client) = spawn_server(&root).await;

    let files: Vec<Value> = client
        .get(format!("{url}/api/files"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let report_entries: Vec<&Value> = files
        .iter()
        .filter(|f| f["path"].as_str().unwrap_or("").starts_with("reports/"))
        .collect();
    let report_paths: Vec<&str> = report_entries
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        report_paths,
        vec![
            "reports/0009-1.md",
            "reports/0009-2.md",
            "reports/0009-10.md",
            "reports/audit-1.md",
        ]
    );
    assert_eq!(report_entries[1]["heading"], "Continuity review");
    assert_eq!(report_entries[2]["heading"], "Report Ten");
    assert_eq!(report_entries[3]["heading"], "Audit Summary");
}

#[tokio::test]
async fn rejects_backslashes_and_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("book");
    let binary = env!("CARGO_BIN_EXE_canon");
    assert!(
        Command::new(binary)
            .arg("init")
            .arg(&root)
            .args(["--concept", "Security"])
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join("manuscript/0001.md"), "ok").unwrap();
    let outside = dir.path().join("secret.md");
    fs::write(&outside, "secret").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, root.join("manuscript/0002.md")).unwrap();

    let (_server, url, client) = spawn_server(&root).await;

    assert_eq!(
        client
            .get(format!("{url}/api/file?path=manuscript%5C0001.md"))
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
    assert_eq!(
        client
            .post(format!("{url}/api/save"))
            .header("x-canon-request", "1")
            .json(&json!({"path": "manuscript\\0001.md", "text": "x"}))
            .send()
            .await
            .unwrap()
            .status(),
        400
    );

    #[cfg(unix)]
    {
        assert_eq!(
            client
                .get(format!("{url}/api/file?path=manuscript/0002.md"))
                .send()
                .await
                .unwrap()
                .status(),
            400
        );
        assert_eq!(
            client
                .post(format!("{url}/api/save"))
                .header("x-canon-request", "1")
                .json(&json!({"path": "manuscript/0002.md", "text": "x"}))
                .send()
                .await
                .unwrap()
                .status(),
            400
        );
    }
}

#[tokio::test]
async fn report_badges_and_examples_library_switching() {
    let dir = tempfile::tempdir().unwrap();
    let examples = dir.path().join("examples");
    let first = examples.join("alpha-book");
    let second = examples.join("beta-book");
    let binary = env!("CARGO_BIN_EXE_canon");
    for (root, concept) in [(&first, "Alpha"), (&second, "Beta")] {
        assert!(
            Command::new(binary)
                .arg("init")
                .arg(root)
                .args(["--concept", concept])
                .status()
                .unwrap()
                .success()
        );
    }
    fs::write(first.join("manuscript/0001.md"), "# One\n\nAlpha body").unwrap();
    fs::write(second.join("manuscript/0001.md"), "# Two\n\nBeta body").unwrap();
    fs::write(
        first.join("reports/0001-1.md"),
        "# Continuity review\n\n0 possible conflicts. Quotes checked locally.\n",
    )
    .unwrap();
    fs::write(
        first.join("reports/0001-2.md"),
        "# Continuity review\n\n1 possible conflicts. Quotes checked locally.\n",
    )
    .unwrap();
    fs::write(
        first.join("reports/0001-3.md"),
        "# Continuity review\n\nModel review fallback enabled after: timeout\n",
    )
    .unwrap();
    fs::write(
        first.join("reports/summary.md"),
        "# Synthesis\n\nAll facts verified.\n",
    )
    .unwrap();

    let (_server, url, client) = spawn_server(&first).await;

    let files: Vec<Value> = client
        .get(format!("{url}/api/files"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let by_path = |p: &str| files.iter().find(|f| f["path"] == p).unwrap();
    assert_eq!(by_path("reports/0001-1.md")["badge"], "0 conflicts");
    assert_eq!(by_path("reports/0001-1.md")["badge_kind"], "ok");
    assert_eq!(by_path("reports/0001-2.md")["badge"], "1 conflict");
    assert_eq!(by_path("reports/0001-2.md")["badge_kind"], "conflict");
    assert_eq!(by_path("reports/0001-3.md")["badge"], "Fallback");
    assert_eq!(by_path("reports/0001-3.md")["badge_kind"], "fallback");
    assert_eq!(by_path("reports/summary.md")["badge"], "Report");
    assert_eq!(by_path("reports/summary.md")["badge_kind"], "report");

    let books: Vec<Value> = client
        .get(format!("{url}/api/books"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(books.len(), 2);
    assert!(
        books
            .iter()
            .any(|b| b["id"] == "ex-beta-book" && b["chapters"] == 1)
    );

    let beta_proj: Value = client
        .get(format!("{url}/api/project"))
        .header("x-canon-book", "ex-beta-book")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(beta_proj["title"], "Beta");
    assert_eq!(beta_proj["engine"]["model"], "subq-savant-1.4");
    assert_eq!(beta_proj["engine"]["ready"], false);
    assert_eq!(beta_proj["engine"]["source"], "missing");

    assert_eq!(
        client
            .get(format!("{url}/api/project"))
            .header("x-canon-book", "ex-../alpha-book")
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
}
