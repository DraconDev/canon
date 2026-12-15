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
