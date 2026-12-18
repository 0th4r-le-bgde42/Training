use miniwc::{format_counts, run, Counts, Options};

fn all() -> Options {
    Options {
        lines: true,
        words: true,
        bytes: true,
    }
}

fn only(lines: bool, words: bool, bytes: bool) -> Options {
    Options {
        lines,
        words,
        bytes,
    }
}

fn counts(lines: usize, words: usize, bytes: usize) -> Counts {
    Counts {
        lines,
        words,
        bytes,
    }
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn temp_file(tag: &str, content: &str) -> String {
    let mut p = std::env::temp_dir();
    p.push(format!("miniwc_{}_{}.txt", std::process::id(), tag));
    std::fs::write(&p, content).unwrap();
    p.to_string_lossy().into_owned()
}

// ---------- partie I

#[test]
fn counts_basic() {
    assert_eq!(Counts::of(""), Counts::default());
    assert_eq!(Counts::of("hello world\n"), counts(1, 2, 12));
    assert_eq!(Counts::of("a\nb"), counts(1, 2, 3));
    assert_eq!(Counts::of("  a   b  \n\n"), counts(2, 2, 11));
}

#[test]
fn counts_bytes_not_chars() {
    assert_eq!(Counts::of("é"), counts(0, 1, 2));
}

// ---------- partie II

#[test]
fn add_counts() {
    assert_eq!(counts(1, 2, 3) + counts(10, 20, 30), counts(11, 22, 33));
    assert_eq!(counts(1, 1, 1) + Counts::default(), counts(1, 1, 1));
}

// ---------- partie III

#[test]
fn parse_no_option_means_all() {
    assert_eq!(Options::parse(&args(&[])), Ok((all(), vec![])));
    assert_eq!(
        Options::parse(&args(&["a.txt", "b.txt"])),
        Ok((all(), args(&["a.txt", "b.txt"])))
    );
}

#[test]
fn parse_selected_options() {
    assert_eq!(
        Options::parse(&args(&["-l"])),
        Ok((only(true, false, false), vec![]))
    );
    assert_eq!(
        Options::parse(&args(&["-w", "-c", "f"])),
        Ok((only(false, true, true), args(&["f"])))
    );
}

#[test]
fn parse_options_anywhere() {
    assert_eq!(
        Options::parse(&args(&["a", "-l", "b"])),
        Ok((only(true, false, false), args(&["a", "b"])))
    );
}

#[test]
fn parse_unknown_option() {
    assert!(Options::parse(&args(&["-x"])).is_err());
    assert!(Options::parse(&args(&["-l", "--nope"])).is_err());
}

// ---------- partie IV

#[test]
fn format_all() {
    let c = counts(3, 5, 21);
    assert_eq!(format_counts(&c, &all(), None), "3 5 21");
    assert_eq!(format_counts(&c, &all(), Some("f.txt")), "3 5 21 f.txt");
}

#[test]
fn format_selected() {
    let c = counts(3, 5, 21);
    assert_eq!(format_counts(&c, &only(true, false, false), None), "3");
    assert_eq!(format_counts(&c, &only(false, true, true), None), "5 21");
    assert_eq!(
        format_counts(&c, &only(true, false, true), Some("x")),
        "3 21 x"
    );
}

// ---------- partie V

#[test]
fn run_stdin() {
    let mut input: &[u8] = b"hello world\nfoo\n";
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let code = run(&all(), &[], &mut input, &mut out, &mut err);
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8(out).unwrap(), "2 3 16\n");
    assert!(err.is_empty());
}

#[test]
fn run_empty_stdin() {
    let mut input: &[u8] = b"";
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    assert_eq!(run(&all(), &[], &mut input, &mut out, &mut err), 0);
    assert_eq!(String::from_utf8(out).unwrap(), "0 0 0\n");
}

#[test]
fn run_one_file_has_no_total() {
    let a = temp_file("one", "a b\n");
    let mut input: &[u8] = b"";
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let code = run(
        &only(true, false, false),
        &[a.clone()],
        &mut input,
        &mut out,
        &mut err,
    );
    assert_eq!(code, 0);
    assert_eq!(String::from_utf8(out).unwrap(), format!("1 {a}\n"));
}

#[test]
fn run_two_files_has_total() {
    let a = temp_file("two_a", "a b\n");
    let b = temp_file("two_b", "c\n");
    let mut input: &[u8] = b"";
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let code = run(
        &all(),
        &[a.clone(), b.clone()],
        &mut input,
        &mut out,
        &mut err,
    );
    assert_eq!(code, 0);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        format!("1 2 4 {a}\n1 1 2 {b}\n2 3 6 total\n")
    );
    assert!(err.is_empty());
}

#[test]
fn run_missing_file_continues() {
    let good = temp_file("miss_good", "x y z\n");
    let missing = "/definitely/not/here.txt".to_string();
    let mut input: &[u8] = b"";
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let code = run(
        &all(),
        &[missing.clone(), good.clone()],
        &mut input,
        &mut out,
        &mut err,
    );
    assert_eq!(code, 1);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        format!("1 3 6 {good}\n1 3 6 total\n")
    );
    assert!(String::from_utf8(err).unwrap().contains(&missing));
}
