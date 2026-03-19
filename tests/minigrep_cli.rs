use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_test_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after unix epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("learn_rust_cli_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn minigrep_cli_supports_whole_word_search() {
    let dir = unique_test_dir("minigrep_whole_word");
    let file = dir.join("sample.txt");
    fs::write(&file, "Rust\nTrust\nrustacean\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args([
            "rust",
            file.to_str().unwrap(),
            "--ignore-case",
            "--whole-word",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("sample.txt:1:Rust"));
    assert!(!stdout.contains("Trust"));
    assert!(!stdout.contains("rustacean"));

    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn minigrep_cli_supports_recursive_directory_search() {
    let dir = unique_test_dir("minigrep_recursive");
    let nested = dir.join("nested");
    fs::create_dir_all(&nested).unwrap();
    let top = dir.join("a.txt");
    let child = nested.join("b.txt");
    fs::write(&top, "alpha\n").unwrap();
    fs::write(&child, "rust inside\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args(["rust", dir.to_str().unwrap(), "--recursive"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("b.txt:1:rust inside"));

    fs::remove_file(top).unwrap();
    fs::remove_file(child).unwrap();
    fs::remove_dir(nested).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn minigrep_cli_prints_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .arg("--help")
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("--whole-word"));
}

#[test]
fn minigrep_cli_uses_exit_code_one_for_no_matches() {
    let dir = unique_test_dir("minigrep_no_match");
    let file = dir.join("sample.txt");
    fs::write(&file, "alpha\nbeta\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args(["rust", file.to_str().unwrap()])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("no matches"));

    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn minigrep_cli_supports_extension_filtering() {
    let dir = unique_test_dir("minigrep_ext");
    let rust_file = dir.join("lib.rs");
    let text_file = dir.join("notes.txt");
    fs::write(&rust_file, "rust\n").unwrap();
    fs::write(&text_file, "rust\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args(["rust", dir.to_str().unwrap(), "--recursive", "--ext", "rs"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("lib.rs:1:rust"));
    assert!(!stdout.contains("notes.txt"));

    fs::remove_file(text_file).unwrap();
    fs::remove_file(dir.join("lib.rs")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn minigrep_cli_supports_ignored_directories() {
    let dir = unique_test_dir("minigrep_ignore_dir");
    let target_dir = dir.join("target");
    let src_dir = dir.join("src");
    fs::create_dir_all(&target_dir).unwrap();
    fs::create_dir_all(&src_dir).unwrap();
    let ignored_file = target_dir.join("ignored.rs");
    let kept_file = src_dir.join("kept.rs");
    fs::write(&ignored_file, "rust\n").unwrap();
    fs::write(&kept_file, "rust\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args([
            "rust",
            dir.to_str().unwrap(),
            "--recursive",
            "--ext",
            "rs",
            "--ignore-dir",
            "target",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("kept.rs:1:rust"));
    assert!(!stdout.contains("ignored.rs"));

    fs::remove_file(ignored_file).unwrap();
    fs::remove_file(dir.join("src").join("kept.rs")).unwrap();
    fs::remove_dir(src_dir).unwrap();
    fs::remove_dir(target_dir).unwrap();
    fs::remove_dir(dir).unwrap();
}
