use minigrep::{search, Config};

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn cfg(pattern: &str, ignore_case: bool, line_numbers: bool) -> Config {
    Config {
        pattern: pattern.to_string(),
        path: "f.txt".to_string(),
        ignore_case,
        line_numbers,
    }
}

#[test]
fn parse_simple() {
    assert_eq!(
        Config::parse(&args(&["foo", "f.txt"])),
        Ok(Config {
            pattern: "foo".to_string(),
            path: "f.txt".to_string(),
            ignore_case: false,
            line_numbers: false,
        })
    );
}

#[test]
fn parse_flags_any_order() {
    let want = Ok(Config {
        pattern: "foo".to_string(),
        path: "f.txt".to_string(),
        ignore_case: true,
        line_numbers: true,
    });
    assert_eq!(Config::parse(&args(&["-i", "-n", "foo", "f.txt"])), want);
    assert_eq!(Config::parse(&args(&["-n", "-i", "foo", "f.txt"])), want);
}

#[test]
fn parse_errors() {
    assert!(Config::parse(&args(&[])).is_err());
    assert!(Config::parse(&args(&["foo"])).is_err());
    assert!(Config::parse(&args(&["foo", "a", "b"])).is_err());
    assert!(Config::parse(&args(&["-x", "foo", "f.txt"])).is_err());
}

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
