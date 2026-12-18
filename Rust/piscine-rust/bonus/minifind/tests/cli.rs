use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_minifind"))
}

fn make_tree(tag: &str) -> PathBuf {
    let mut root = std::env::temp_dir();
    root.push(format!("minifind_cli_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("b/d")).unwrap();
    fs::write(root.join("a.txt"), "a").unwrap();
    fs::write(root.join("b/c.txt"), "c").unwrap();
    fs::write(root.join("b/d/e.rs"), "e").unwrap();
    fs::write(root.join("z.md"), "z").unwrap();
    root
}

fn lines(root: &PathBuf, items: &[&str]) -> String {
    items
        .iter()
        .map(|s| format!("{}\n", root.join(s).display()))
        .collect()
}

#[test]
fn lists_everything() {
    let root = make_tree("all");
    let out = bin().arg(&root).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        lines(&root, &["a.txt", "b", "b/c.txt", "b/d", "b/d/e.rs", "z.md"])
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn options_in_any_order() {
    let root = make_tree("opts");
    let out = bin().args(["-type", "d"]).arg(&root).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        lines(&root, &["b", "b/d"])
    );

    let out = bin()
        .arg(&root)
        .args(["-name", "txt", "-type", "f"])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        lines(&root, &["a.txt", "b/c.txt"])
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn no_result_is_still_code_0() {
    let root = make_tree("none");
    let out = bin().arg(&root).args(["-name", "zzz"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn missing_dir_is_code_2() {
    let out = bin().arg("/definitely/not/here").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());
    assert!(out.stdout.is_empty());
}

#[test]
fn bad_args_is_code_2() {
    let out = bin().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());

    let out = bin().args([".", "-type", "x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
