use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_minigrep"))
}

fn file(tag: &str, content: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("minigrep_{}_{}.txt", std::process::id(), tag));
    std::fs::write(&p, content).unwrap();
    p
}

fn sample_file(tag: &str) -> PathBuf {
    file(tag, "hello world\nfoo\nHello again\n")
}

/// Deux fichiers de contenu différent, pour les tests à plusieurs fichiers.
///   a : "hello world", "foo"
///   b : "Hello again", "hello there"
fn pair(tag: &str) -> (PathBuf, PathBuf) {
    (
        file(&format!("{tag}_a"), "hello world\nfoo\n"),
        file(&format!("{tag}_b"), "Hello again\nhello there\n"),
    )
}

fn cleanup(files: &[&Path]) {
    for f in files {
        let _ = std::fs::remove_file(f);
    }
}

/// Lance minigrep avec `flags`, puis le motif, puis les fichiers donnés.
fn grep(flags: &[&str], pattern: &str, files: &[&Path]) -> Output {
    bin().args(flags).arg(pattern).args(files).output().unwrap()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

// ---------- comportement de base, avec un seul fichier : aucun préfixe

#[test]
fn match_found() {
    let f = sample_file("found");
    let out = grep(&[], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "hello world\n");
    cleanup(&[&f]);
}

#[test]
fn flags() {
    let f = sample_file("flags");
    let out = grep(&["-i", "-n"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "1:hello world\n3:Hello again\n");
    cleanup(&[&f]);
}

#[test]
fn no_match() {
    let f = sample_file("nomatch");
    let out = grep(&[], "zzz", &[&f]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    cleanup(&[&f]);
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

#[test]
fn unknown_option() {
    let f = sample_file("unknown");
    let out = grep(&["-x"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(2));
    assert!(!out.stderr.is_empty());
    assert!(out.stdout.is_empty());
    cleanup(&[&f]);
}

// ---------- -v

#[test]
fn invert() {
    let f = sample_file("invert");
    let out = grep(&["-v"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "foo\nHello again\n");
    cleanup(&[&f]);
}

#[test]
fn invert_with_line_numbers() {
    let f = sample_file("invert_n");
    let out = grep(&["-v", "-n"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "2:foo\n3:Hello again\n");
    cleanup(&[&f]);
}

#[test]
fn invert_with_ignore_case() {
    let f = sample_file("invert_i");
    let out = grep(&["-v", "-i"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "foo\n");
    cleanup(&[&f]);
}

#[test]
fn invert_when_every_line_matches_is_code_1() {
    let f = sample_file("invert_none");
    let out = grep(&["-v"], "o", &[&f]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    cleanup(&[&f]);
}

// ---------- -c

#[test]
fn count() {
    let f = sample_file("count");
    let out = grep(&["-c"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "1\n");
    cleanup(&[&f]);
}

#[test]
fn count_with_ignore_case() {
    let f = sample_file("count_i");
    let out = grep(&["-c", "-i"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "2\n");
    cleanup(&[&f]);
}

#[test]
fn count_without_match_prints_zero_and_exits_1() {
    let f = sample_file("count_zero");
    let out = grep(&["-c"], "zzz", &[&f]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "0\n");
    cleanup(&[&f]);
}

#[test]
fn count_ignores_line_numbers() {
    let f = sample_file("count_n");
    let out = grep(&["-c", "-n"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "1\n");
    cleanup(&[&f]);
}

#[test]
fn count_with_invert_counts_the_other_lines() {
    let f = sample_file("count_v");
    let out = grep(&["-c", "-v"], "hello", &[&f]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "2\n");
    cleanup(&[&f]);
}

#[test]
fn count_with_invert_when_every_line_matches() {
    let f = sample_file("count_v_none");
    let out = grep(&["-c", "-v"], "o", &[&f]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "0\n");
    cleanup(&[&f]);
}

// ---------- plusieurs fichiers : chaque ligne est préfixée par `chemin:`

#[test]
fn several_files_are_prefixed() {
    let (a, b) = pair("prefix");
    let out = grep(&[], "hello", &[&a, &b]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        format!("{}:hello world\n{}:hello there\n", a.display(), b.display())
    );
    cleanup(&[&a, &b]);
}

#[test]
fn several_files_with_line_numbers() {
    let (a, b) = pair("prefix_n");
    let out = grep(&["-n"], "hello", &[&a, &b]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        format!(
            "{}:1:hello world\n{}:2:hello there\n",
            a.display(),
            b.display()
        )
    );
    cleanup(&[&a, &b]);
}

#[test]
fn several_files_with_invert() {
    let (a, b) = pair("prefix_v");
    let out = grep(&["-v"], "hello", &[&a, &b]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        format!("{}:foo\n{}:Hello again\n", a.display(), b.display())
    );
    cleanup(&[&a, &b]);
}

#[test]
fn several_files_keep_the_argument_order() {
    let (a, b) = pair("order");
    let out = grep(&[], "hello", &[&b, &a]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        format!("{}:hello there\n{}:hello world\n", b.display(), a.display())
    );
    cleanup(&[&a, &b]);
}

#[test]
fn several_files_without_any_match_is_code_1() {
    let (a, b) = pair("nomatch");
    let out = grep(&[], "zzz", &[&a, &b]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    cleanup(&[&a, &b]);
}

// ---------- plusieurs fichiers avec -c : une ligne `chemin:nombre` par fichier

#[test]
fn count_with_several_files() {
    let (a, b) = pair("count");
    let out = grep(&["-c", "-i"], "hello", &[&a, &b]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stdout(&out),
        format!("{}:1\n{}:2\n", a.display(), b.display())
    );
    cleanup(&[&a, &b]);
}

#[test]
fn count_with_several_files_shows_zero_counts() {
    let (a, b) = pair("count_zero");
    let out = grep(&["-c"], "again", &[&a, &b]);
    assert_eq!(out.status.code(), Some(0));
    // a ne contient pas "again" (0), b le contient une fois (1)
    assert_eq!(
        stdout(&out),
        format!("{}:0\n{}:1\n", a.display(), b.display())
    );
    cleanup(&[&a, &b]);
}

#[test]
fn count_with_several_files_and_no_match_at_all() {
    let (a, b) = pair("count_none");
    let out = grep(&["-c"], "zzz", &[&a, &b]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stdout(&out),
        format!("{}:0\n{}:0\n", a.display(), b.display())
    );
    cleanup(&[&a, &b]);
}

// ---------- plusieurs fichiers : les erreurs n'arrêtent pas les autres

#[test]
fn a_missing_file_does_not_stop_the_others() {
    let (a, _) = pair("missing");
    let missing = "/definitely/not/here.txt";
    let out = bin().arg("hello").arg(missing).arg(&a).output().unwrap();
    // la ligne trouvée est quand même affichée, avec son préfixe...
    assert_eq!(stdout(&out), format!("{}:hello world\n", a.display()));
    // ... l'erreur est signalée sur stderr, avec le nom du fichier...
    assert!(stderr(&out).contains(missing));
    // ... et le code de retour dit qu'il y a eu une erreur, même avec des résultats
    assert_eq!(out.status.code(), Some(2));
    cleanup(&[&a]);
}

#[test]
fn only_missing_files_is_code_2() {
    let out = bin()
        .args(["hello", "/nope/one.txt", "/nope/two.txt"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = stderr(&out);
    assert!(err.contains("/nope/one.txt"));
    assert!(err.contains("/nope/two.txt"));
}

#[test]
fn a_directory_is_an_error_not_a_crash() {
    let (a, _) = pair("dir");
    let dir = std::env::temp_dir().join(format!("minigrep_{}_dir", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let out = bin().arg("hello").arg(&dir).arg(&a).output().unwrap();
    assert_eq!(stdout(&out), format!("{}:hello world\n", a.display()));
    assert!(!out.stderr.is_empty());
    assert_eq!(out.status.code(), Some(2));

    let _ = std::fs::remove_dir(&dir);
    cleanup(&[&a]);
}
