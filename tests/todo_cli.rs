use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_test_file(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("learn_rust_todo_cli_{name}_{nanos}.txt"))
}

#[test]
fn todo_cli_persists_state_between_runs() {
    let file = unique_test_file("persist");

    let first = Command::new(env!("CARGO_BIN_EXE_todo"))
        .args([
            "--file",
            file.to_str().unwrap(),
            "add learn rust",
            "add write tests",
            "list",
        ])
        .output()
        .unwrap();

    assert!(first.status.success());
    let first_stdout = String::from_utf8(first.stdout).unwrap();
    assert!(first_stdout.contains("added todo #1"));
    assert!(first_stdout.contains("[ ] 1 learn rust"));

    let second = Command::new(env!("CARGO_BIN_EXE_todo"))
        .args(["--file", file.to_str().unwrap(), "complete 1", "list"])
        .output()
        .unwrap();

    assert!(second.status.success());
    let second_stdout = String::from_utf8(second.stdout).unwrap();
    assert!(second_stdout.contains("completed todo #1"));
    assert!(second_stdout.contains("[x] 1 learn rust"));

    let persisted = fs::read_to_string(&file).unwrap();
    assert!(persisted.contains("version=1"));
    assert!(persisted.contains("item\tid=1\tdone=true\ttitle=learn rust"));

    fs::remove_file(file).unwrap();
}

#[test]
fn todo_cli_supports_edit_clear_and_filtered_lists() {
    let file = unique_test_file("advanced");

    let output = Command::new(env!("CARGO_BIN_EXE_todo"))
        .args([
            "--file",
            file.to_str().unwrap(),
            "add learn rust",
            "add write tests",
            "edit 2 write more tests",
            "complete 1",
            "list pending",
            "clear-completed",
            "list",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("edited todo #2"));
    assert!(stdout.contains("[ ] 2 write more tests"));
    assert!(stdout.contains("cleared 1 completed todo(s)"));
    assert!(!stdout.contains("[x] 1 learn rust"));

    fs::remove_file(file).unwrap();
}

#[test]
fn todo_cli_prints_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_todo"))
        .arg("--help")
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("--file <path>"));
}

#[test]
fn todo_cli_uses_exit_code_two_for_invalid_input() {
    let output = Command::new(env!("CARGO_BIN_EXE_todo")).output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("usage: cargo run --bin todo"));
}
