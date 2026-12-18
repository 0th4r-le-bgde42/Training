use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn tmp(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("minish_cli_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

fn run_shell(cwd: &PathBuf, input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_minish"))
        .current_dir(cwd)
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

#[test]
fn runs_commands_and_exits_with_code() {
    let cwd = tmp("exit");
    let out = run_shell(&cwd, "echo hello\npwd\nexit 3\n");
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("hello\n{}\n", cwd.display())
    );
    assert!(out.stderr.is_empty());
}

#[test]
fn no_prompt_when_input_is_not_a_terminal() {
    let cwd = tmp("prompt");
    let out = run_shell(&cwd, "echo only\n");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "only\n");
}

#[test]
fn eof_exits_with_zero_by_default() {
    let cwd = tmp("eof");
    let out = run_shell(&cwd, "echo hi\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "hi\n");
}

#[test]
fn eof_exits_with_last_status() {
    let cwd = tmp("eof_status");
    let out = run_shell(&cwd, "cd /definitely/not/here\n");
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stderr.is_empty());
}

#[test]
fn exit_stops_reading_the_input() {
    let cwd = tmp("stop");
    let out = run_shell(&cwd, "exit 4\necho never\n");
    assert_eq!(out.status.code(), Some(4));
    assert!(out.stdout.is_empty());
}

#[test]
fn a_syntax_error_does_not_stop_the_shell() {
    let cwd = tmp("syntax");
    let out = run_shell(&cwd, "echo \"oops\necho ok\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "ok\n");
    assert!(!out.stderr.is_empty());
}

#[test]
fn redirection_and_cd_work_together() {
    let cwd = tmp("redir");
    fs::create_dir_all(cwd.join("sub")).unwrap();
    let out = run_shell(&cwd, "cd sub\necho data > f.txt\nexit\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(cwd.join("sub").join("f.txt")).unwrap(),
        "data\n"
    );
}
