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

#[test]
fn sparse_chapters_volumes_and_nested_compile_output() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_canon"))
            .current_dir(dir.path())
            .args(args)
            .env("SUBQ_API_KEY", "")
            .output()
            .unwrap()
    };

    assert!(
        run(&["init", "series", "--concept", "Two volumes"])
            .status
            .success()
    );
    let root = dir.path().join("series");
    fs::write(root.join("manuscript/0001.md"), "Chapter One").unwrap();
    fs::write(root.join("manuscript/0003.md"), "Chapter Three").unwrap();
    fs::write(root.join("manuscript/0005.md"), "Chapter Five").unwrap();

    // Default compilation without [[volumes]] works with sparse numbering and nested output path
    assert!(
        run(&[
            "compile",
            "-p",
            "series",
            "--output",
            "nested/dir/default.md"
        ])
        .status
        .success()
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("nested/dir/default.md")).unwrap(),
        "Chapter One\n\nChapter Three\n\nChapter Five"
    );

    // Add [[volumes]] where 0005.md is outside configured range (1..=3) and add 0004.md for Vol II
    fs::write(root.join("manuscript/0004.md"), "Chapter Four").unwrap();
    fs::write(
        root.join("canon.toml"),
        r#"author = "Anonymous"
concept = "Two volumes"
style = ""

[[volumes]]
title = "Volume I: Dawn"
subtitle = "First half"
start_chapter = 1
end_chapter = 3

[[volumes]]
title = "Volume II: Dusk"
start_chapter = 4
end_chapter = 4
"#,
    )
    .unwrap();

    assert!(
        run(&[
            "compile",
            "-p",
            "series",
            "--output",
            "nested/dir/volumes.md"
        ])
        .status
        .success()
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("nested/dir/volumes.md")).unwrap(),
        "# Volume I: Dawn\n\n_First half_\n\nChapter One\n\nChapter Three\n\n# Volume II: Dusk\n\nChapter Four\n\nChapter Five"
    );
}
