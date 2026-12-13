use std::{fs, process::Command};
#[test]
fn book_lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_canon"))
            .current_dir(dir.path())
            .args(args)
            .env("SUBQ_API_KEY", "")
            .output()
            .unwrap()
    };
    let init = ["init", "story", "--concept", "The crossing"];
    assert!(run(&init).status.success());
    assert!(!run(&init).status.success());
    let write = |p: &str, t: &str| fs::write(dir.path().join("story").join(p), t).unwrap();
    write("manuscript/0002.md", "Second");
    write("manuscript/0001.md", "First");
    write("bible/cast.txt", "names");
    write("reports/private.md", "exclude");
    let files = String::from_utf8(run(&["context", "-p", "story"]).stdout).unwrap();
    assert!(files.contains("4 files") && files.contains("cast.txt") && !files.contains("private"));
    let compile = ["compile", "-p", "story"];
    assert!(run(&compile).status.success());
    assert_eq!(
        fs::read_to_string(dir.path().join("book.md")).unwrap(),
        "First\n\nSecond"
    );
    assert!(!run(&compile).status.success());
    assert!(!run(&["write", "-p", "story"]).status.success());
}
