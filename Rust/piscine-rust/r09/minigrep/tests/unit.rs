use minigrep::{search, Config};

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn cfg(pattern: &str, ignore_case: bool, line_numbers: bool) -> Config {
    Config {
        pattern: pattern.to_string(),
        paths: vec!["f.txt".to_string()],
        ignore_case,
        line_numbers,
        invert: false,
        count_only: false,
    }
}

fn cfg_invert(pattern: &str, ignore_case: bool, line_numbers: bool) -> Config {
    Config {
        invert: true,
        ..cfg(pattern, ignore_case, line_numbers)
    }
}

fn want(
    paths: &[&str],
    ignore_case: bool,
    line_numbers: bool,
    invert: bool,
    count_only: bool,
) -> Result<Config, String> {
    Ok(Config {
        pattern: "foo".to_string(),
        paths: args(paths),
        ignore_case,
        line_numbers,
        invert,
        count_only,
    })
}

// ---------- parse

#[test]
fn parse_simple() {
    assert_eq!(
        Config::parse(&args(&["foo", "f.txt"])),
        want(&["f.txt"], false, false, false, false)
    );
}

#[test]
fn parse_flags_any_order() {
    let w = || want(&["f.txt"], true, true, false, false);
    assert_eq!(Config::parse(&args(&["-i", "-n", "foo", "f.txt"])), w());
    assert_eq!(Config::parse(&args(&["-n", "-i", "foo", "f.txt"])), w());
}

#[test]
fn parse_invert() {
    assert_eq!(
        Config::parse(&args(&["-v", "foo", "f.txt"])),
        want(&["f.txt"], false, false, true, false)
    );
}

#[test]
fn parse_count() {
    assert_eq!(
        Config::parse(&args(&["-c", "foo", "f.txt"])),
        want(&["f.txt"], false, false, false, true)
    );
}

#[test]
fn parse_all_flags_in_any_order() {
    let w = || want(&["f.txt"], true, true, true, true);
    assert_eq!(
        Config::parse(&args(&["-v", "-c", "-i", "-n", "foo", "f.txt"])),
        w()
    );
    assert_eq!(
        Config::parse(&args(&["-n", "-i", "-c", "-v", "foo", "f.txt"])),
        w()
    );
}

// ---------- parse avec plusieurs fichiers

#[test]
fn parse_several_files_keeps_their_order() {
    assert_eq!(
        Config::parse(&args(&["foo", "c.txt", "a.txt", "b.txt"])),
        want(&["c.txt", "a.txt", "b.txt"], false, false, false, false)
    );
}

#[test]
fn parse_several_files_with_flags() {
    assert_eq!(
        Config::parse(&args(&["-n", "foo", "a.txt", "b.txt"])),
        want(&["a.txt", "b.txt"], false, true, false, false)
    );
}

#[test]
fn parse_flags_between_the_files() {
    // le premier positionnel est le motif, les autres sont des fichiers,
    // et les options peuvent se glisser n'importe où
    assert_eq!(
        Config::parse(&args(&["foo", "a.txt", "-n", "b.txt", "-i"])),
        want(&["a.txt", "b.txt"], true, true, false, false)
    );
}

#[test]
fn parse_errors() {
    assert!(Config::parse(&args(&[])).is_err());
    assert!(Config::parse(&args(&["foo"])).is_err());
    assert!(Config::parse(&args(&["-n", "foo"])).is_err());
    assert!(Config::parse(&args(&["-x", "foo", "f.txt"])).is_err());
    assert!(Config::parse(&args(&["foo", "a.txt", "-x"])).is_err());
}

// ---------- search

const TEXT: &str = "hello world\nfoo\nHello again\n";

#[test]
fn search_case_sensitive() {
    assert_eq!(
        search(TEXT, &cfg("hello", false, false)),
        vec!["hello world"]
    );
}

#[test]
fn search_ignore_case() {
    assert_eq!(
        search(TEXT, &cfg("hello", true, false)),
        vec!["hello world", "Hello again"]
    );
}

#[test]
fn search_line_numbers() {
    assert_eq!(
        search(TEXT, &cfg("hello", true, true)),
        vec!["1:hello world", "3:Hello again"]
    );
}

#[test]
fn search_no_match() {
    assert!(search(TEXT, &cfg("zzz", false, false)).is_empty());
}

#[test]
fn search_never_adds_the_file_name() {
    // le préfixe `fichier:` est ajouté par `run`, pas par `search`
    let mut c = cfg("hello", false, false);
    c.paths = vec!["a.txt".to_string(), "b.txt".to_string()];
    assert_eq!(search(TEXT, &c), vec!["hello world"]);
}

// ---------- search avec -v

#[test]
fn invert_keeps_the_lines_without_the_pattern() {
    assert_eq!(
        search(TEXT, &cfg_invert("hello", false, false)),
        vec!["foo", "Hello again"]
    );
}

#[test]
fn invert_with_ignore_case() {
    assert_eq!(search(TEXT, &cfg_invert("hello", true, false)), vec!["foo"]);
}

#[test]
fn invert_keeps_the_real_line_numbers() {
    assert_eq!(
        search(TEXT, &cfg_invert("hello", false, true)),
        vec!["2:foo", "3:Hello again"]
    );
    assert_eq!(
        search(TEXT, &cfg_invert("hello", true, true)),
        vec!["2:foo"]
    );
}

#[test]
fn invert_when_every_line_matches() {
    // "o" est dans les trois lignes
    assert!(search(TEXT, &cfg_invert("o", false, false)).is_empty());
}

#[test]
fn invert_when_no_line_matches() {
    assert_eq!(
        search(TEXT, &cfg_invert("zzz", false, false)),
        vec!["hello world", "foo", "Hello again"]
    );
}
