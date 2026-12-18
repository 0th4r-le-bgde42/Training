use std::io::Write;
use std::process::{Command, Output, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_miniwc"))
}

fn run_with_stdin(args: &[&str], input: &str) -> Output {
    let mut child = bin()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn temp_file(tag: &str, content: &str) -> String {
    let mut p = std::env::temp_dir();
    p.push(format!("miniwc_cli_{}_{}.txt", std::process::id(), tag));
    std::fs::write(&p, content).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn stdin_lines_only() {
    let out = run_with_stdin(&["-l"], "a\nb\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "2\n");
}

#[test]
fn stdin_all() {
    let out = run_with_stdin(&[], "hello world\nfoo\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "2 3 16\n");
}

#[test]
fn file_argument() {
    let f = temp_file("file", "one two\n");
    let out = bin().arg(&f).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("1 2 8 {f}\n"));
}

#[test]
fn missing_file_is_code_1() {
    let out = bin().arg("/definitely/not/here.txt").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stderr.is_empty());
}

#[test]
fn unknown_option_is_code_2() {
    let out = bin().arg("-x").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());
    assert!(out.stdout.is_empty());
}
