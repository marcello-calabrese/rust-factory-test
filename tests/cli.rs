use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wordcount"))
        .args(args)
        .output()
        .expect("wordcount should start")
}

/// Writes a file in Cargo's temp folder. Each test uses its own name.
fn file(name: &str, content: &[u8]) -> String {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, content).expect("test file should be written");
    path.to_str().expect("UTF-8 path").to_owned()
}

fn assert_fails(out: &Output, code: i32, message: &str) {
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(code));
    assert!(out.stdout.is_empty(), "stdout should be empty");
    assert!(stderr.contains(message), "unexpected stderr: {stderr}");
}

#[test]
fn rule_1_prints_one_line() {
    let out = run(&[&file("basic.txt", b"hello world\nbye\n")]);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"lines: 2, words: 3, chars: 16\n");
}

#[test]
fn rule_5_empty_file() {
    let out = run(&[&file("empty.txt", b"")]);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"lines: 0, words: 0, chars: 0\n");
}

#[test]
fn rule_6_missing_file() {
    assert_fails(&run(&["no-such-file.txt"]), 1, "no-such-file.txt");
}

#[test]
fn rule_6_invalid_utf8() {
    let path = file("invalid.txt", &[0xff, 0xfe, 0x41]);
    assert_fails(&run(&[&path]), 1, "invalid.txt");
}

#[test]
fn rule_7_wrong_argument_count() {
    assert_fails(&run(&[]), 2, "Usage:");
    assert_fails(&run(&["a", "b"]), 2, "Usage:");
}
