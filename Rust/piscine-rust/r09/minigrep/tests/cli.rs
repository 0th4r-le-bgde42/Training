use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_minigrep"))
}

fn sample_file(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("minigrep_{}_{}.txt", std::process::id(), tag));
    std::fs::write(&p, "hello world\nfoo\nHello again\n").unwrap();
    p
}

#[test]
fn match_found() {
    let f = sample_file("found");
    let out = bin().arg("hello").arg(&f).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "hello world\n");
    let _ = std::fs::remove_file(f);
}

#[test]
fn flags() {
    let f = sample_file("flags");
    let out = bin().args(["-i", "-n", "hello"]).arg(&f).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "1:hello world\n3:Hello again\n"
    );
    let _ = std::fs::remove_file(f);
}

#[test]
fn no_match() {
    let f = sample_file("nomatch");
    let out = bin().arg("zzz").arg(&f).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let _ = std::fs::remove_file(f);
}

#[test]
fn missing_file() {
    let out = bin()
        .args(["foo", "/definitely/not/here.txt"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());
    assert!(out.stdout.is_empty());
}

#[test]
fn bad_args() {
    let out = bin().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());
}
