use minish::{parse, tokenize, Command, Outcome, Redirect, Shell};
use std::fs;
use std::path::PathBuf;

fn toks(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn cmd(program: &str, args: &[&str], stdout: Option<Redirect>) -> Command {
    Command {
        program: program.to_string(),
        args: toks(args),
        stdout,
    }
}

fn tmp(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("minish_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

fn run(sh: &mut Shell, line: &str) -> (Outcome, String, String) {
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let o = sh.run_line(line, &mut out, &mut err);
    (
        o,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

// ---------- étape 1 : tokenize

#[test]
fn tokenize_plain() {
    assert_eq!(
        tokenize("echo  hello   world"),
        Ok(toks(&["echo", "hello", "world"]))
    );
    assert_eq!(tokenize("  a   b  "), Ok(toks(&["a", "b"])));
    assert_eq!(tokenize(""), Ok(vec![]));
    assert_eq!(tokenize("   "), Ok(vec![]));
}

#[test]
fn tokenize_double_quotes() {
    assert_eq!(
        tokenize(r#"echo "hello world""#),
        Ok(toks(&["echo", "hello world"]))
    );
    assert_eq!(tokenize(r#"echo "a  b""#), Ok(toks(&["echo", "a  b"])));
}

#[test]
fn tokenize_single_quotes() {
    assert_eq!(
        tokenize(r#"echo 'say "hi"  now'"#),
        Ok(toks(&["echo", r#"say "hi"  now"#]))
    );
}

#[test]
fn tokenize_quotes_glued_to_text() {
    assert_eq!(tokenize(r#"a"b c"d"#), Ok(toks(&["ab cd"])));
}

#[test]
fn tokenize_empty_quoted_word_exists() {
    assert_eq!(tokenize(r#"echo """#), Ok(toks(&["echo", ""])));
    assert_eq!(tokenize("echo ''"), Ok(toks(&["echo", ""])));
}

#[test]
fn tokenize_unterminated_quote() {
    assert!(tokenize(r#"echo "abc"#).is_err());
    assert!(tokenize("echo 'abc").is_err());
}

#[test]
fn tokenize_keeps_redirection_words() {
    assert_eq!(
        tokenize("echo hi > out"),
        Ok(toks(&["echo", "hi", ">", "out"]))
    );
}

// ---------- étape 2 : parse

#[test]
fn parse_blank_line() {
    assert_eq!(parse(""), Ok(None));
    assert_eq!(parse("   "), Ok(None));
}

#[test]
fn parse_simple_command() {
    assert_eq!(
        parse("ls -l /tmp"),
        Ok(Some(cmd("ls", &["-l", "/tmp"], None)))
    );
    assert_eq!(parse("pwd"), Ok(Some(cmd("pwd", &[], None))));
}

#[test]
fn parse_redirections() {
    assert_eq!(
        parse("echo hi > out.txt"),
        Ok(Some(cmd(
            "echo",
            &["hi"],
            Some(Redirect::Truncate("out.txt".to_string()))
        )))
    );
    assert_eq!(
        parse("echo hi >> out.txt"),
        Ok(Some(cmd(
            "echo",
            &["hi"],
            Some(Redirect::Append("out.txt".to_string()))
        )))
    );
}

#[test]
fn parse_errors() {
    assert!(parse(r#"echo "unterminated"#).is_err());
    assert!(parse("echo hi >").is_err());
    assert!(parse("> f").is_err());
    assert!(parse("echo a > f g").is_err());
    assert!(parse("echo a > f > g").is_err());
}

// ---------- étape 3 : commandes internes

#[test]
fn builtin_echo() {
    let mut sh = Shell::new(tmp("echo"));
    assert_eq!(
        run(&mut sh, "echo hello   world"),
        (
            Outcome::Continue,
            "hello world\n".to_string(),
            String::new()
        )
    );
    assert_eq!(run(&mut sh, "echo").1, "\n");
    assert_eq!(run(&mut sh, r#"echo "a  b""#).1, "a  b\n");
    assert_eq!(sh.last_status, 0);
}

#[test]
fn builtin_blank_line_keeps_status() {
    let mut sh = Shell::new(tmp("blank"));
    sh.last_status = 5;
    let (o, out, err) = run(&mut sh, "   ");
    assert_eq!(o, Outcome::Continue);
    assert!(out.is_empty() && err.is_empty());
    assert_eq!(sh.last_status, 5);
}

#[test]
fn builtin_pwd() {
    let cwd = tmp("pwd");
    let mut sh = Shell::new(cwd.clone());
    let (o, out, _) = run(&mut sh, "pwd");
    assert_eq!(o, Outcome::Continue);
    assert_eq!(out, format!("{}\n", cwd.display()));
}

#[test]
fn builtin_cd_relative_and_parent() {
    let cwd = tmp("cd");
    fs::create_dir_all(cwd.join("sub")).unwrap();
    let mut sh = Shell::new(cwd.clone());

    run(&mut sh, "cd sub");
    assert_eq!(sh.last_status, 0);
    assert_eq!(
        run(&mut sh, "pwd").1,
        format!("{}\n", cwd.join("sub").display())
    );

    run(&mut sh, "cd ..");
    assert_eq!(sh.last_status, 0);
    assert_eq!(run(&mut sh, "pwd").1, format!("{}\n", cwd.display()));
}

#[test]
fn builtin_cd_absolute() {
    let cwd = tmp("cd_abs");
    let other = tmp("cd_abs_other");
    let mut sh = Shell::new(cwd);
    run(&mut sh, &format!("cd {}", other.display()));
    assert_eq!(sh.last_status, 0);
    assert_eq!(sh.cwd, other);
}

#[test]
fn builtin_cd_errors_leave_cwd_untouched() {
    let cwd = tmp("cd_err");
    fs::write(cwd.join("file.txt"), "x").unwrap();
    let mut sh = Shell::new(cwd.clone());

    let (o, out, err) = run(&mut sh, "cd nope");
    assert_eq!(o, Outcome::Continue);
    assert!(out.is_empty());
    assert!(!err.is_empty());
    assert_eq!(sh.last_status, 1);
    assert_eq!(sh.cwd, cwd);

    let (_, _, err) = run(&mut sh, "cd file.txt");
    assert!(!err.is_empty());
    assert_eq!(sh.last_status, 1);
    assert_eq!(sh.cwd, cwd);
}

#[test]
fn builtin_exit() {
    let mut sh = Shell::new(tmp("exit"));
    assert_eq!(run(&mut sh, "exit").0, Outcome::Exit(0));
    assert_eq!(run(&mut sh, "exit 3").0, Outcome::Exit(3));
}

#[test]
fn builtin_exit_uses_last_status() {
    let mut sh = Shell::new(tmp("exit_last"));
    run(&mut sh, "cd /definitely/not/here");
    assert_eq!(sh.last_status, 1);
    assert_eq!(run(&mut sh, "exit").0, Outcome::Exit(1));
}

#[test]
fn builtin_exit_with_garbage_does_not_quit() {
    let mut sh = Shell::new(tmp("exit_bad"));
    let (o, _, err) = run(&mut sh, "exit abc");
    assert_eq!(o, Outcome::Continue);
    assert!(!err.is_empty());
    assert_eq!(sh.last_status, 2);
}

#[test]
fn builtin_syntax_error_continues() {
    let mut sh = Shell::new(tmp("syntax"));
    let (o, out, err) = run(&mut sh, r#"echo "oops"#);
    assert_eq!(o, Outcome::Continue);
    assert!(out.is_empty());
    assert!(!err.is_empty());
    assert_eq!(sh.last_status, 2);
}

// ---------- étape 3 : commandes externes (Unix)

#[cfg(unix)]
#[test]
fn external_status_codes() {
    let mut sh = Shell::new(tmp("ext_status"));
    run(&mut sh, "true");
    assert_eq!(sh.last_status, 0);
    run(&mut sh, "false");
    assert_eq!(sh.last_status, 1);
    run(&mut sh, r#"sh -c "exit 7""#);
    assert_eq!(sh.last_status, 7);
}

#[cfg(unix)]
#[test]
fn external_not_found() {
    let mut sh = Shell::new(tmp("ext_nf"));
    let (o, _, err) = run(&mut sh, "definitely_not_a_command_xyz");
    assert_eq!(o, Outcome::Continue);
    assert!(err.contains("command not found"));
    assert_eq!(sh.last_status, 127);
}

#[cfg(unix)]
#[test]
fn external_runs_in_the_shell_cwd() {
    let cwd = tmp("ext_cwd");
    fs::create_dir_all(cwd.join("sub")).unwrap();
    let mut sh = Shell::new(cwd.clone());
    run(&mut sh, "cd sub");
    run(&mut sh, "touch marker");
    assert_eq!(sh.last_status, 0);
    assert!(cwd.join("sub").join("marker").exists());
    assert!(!cwd.join("marker").exists());
}

// ---------- étape 4 : redirections

#[test]
fn redirect_builtin_truncate_then_append() {
    let cwd = tmp("redir");
    let mut sh = Shell::new(cwd.clone());

    let (o, out, err) = run(&mut sh, "echo hi > f.txt");
    assert_eq!(o, Outcome::Continue);
    assert!(out.is_empty() && err.is_empty());
    assert_eq!(fs::read_to_string(cwd.join("f.txt")).unwrap(), "hi\n");

    run(&mut sh, "echo yo >> f.txt");
    assert_eq!(fs::read_to_string(cwd.join("f.txt")).unwrap(), "hi\nyo\n");

    run(&mut sh, "echo reset > f.txt");
    assert_eq!(fs::read_to_string(cwd.join("f.txt")).unwrap(), "reset\n");
    assert_eq!(sh.last_status, 0);
}

#[test]
fn redirect_creates_the_file_even_without_output() {
    let cwd = tmp("redir_empty");
    let mut sh = Shell::new(cwd.clone());
    run(&mut sh, "cd . > empty.txt");
    assert!(cwd.join("empty.txt").exists());
}

#[test]
fn redirect_is_relative_to_the_shell_cwd() {
    let cwd = tmp("redir_cwd");
    fs::create_dir_all(cwd.join("sub")).unwrap();
    let mut sh = Shell::new(cwd.clone());
    run(&mut sh, "cd sub");
    run(&mut sh, "echo x > f.txt");
    assert!(cwd.join("sub").join("f.txt").exists());
    assert!(!cwd.join("f.txt").exists());
}

#[test]
fn redirect_to_unopenable_file_skips_the_command() {
    let cwd = tmp("redir_bad");
    let mut sh = Shell::new(cwd);
    let (o, out, err) = run(&mut sh, "echo hi > no_such_dir/f.txt");
    assert_eq!(o, Outcome::Continue);
    assert!(out.is_empty());
    assert!(!err.is_empty());
    assert_eq!(sh.last_status, 1);
}

#[cfg(unix)]
#[test]
fn redirect_external_command() {
    let cwd = tmp("redir_ext");
    let mut sh = Shell::new(cwd.clone());
    run(&mut sh, "printf hi > out.txt");
    assert_eq!(sh.last_status, 0);
    assert_eq!(fs::read_to_string(cwd.join("out.txt")).unwrap(), "hi");
    run(&mut sh, "printf yo >> out.txt");
    assert_eq!(fs::read_to_string(cwd.join("out.txt")).unwrap(), "hiyo");
}
