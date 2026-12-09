use r06_ex02::Parser;

#[test]
fn tokens() {
    let mut p = Parser::new("  a bb   ccc ");
    assert_eq!(p.next_token(), Some("a"));
    assert_eq!(p.next_token(), Some("bb"));
    assert_eq!(p.next_token(), Some("ccc"));
    assert_eq!(p.next_token(), None);
    assert_eq!(p.next_token(), None);
}

#[test]
fn empty() {
    assert_eq!(Parser::new("").next_token(), None);
    assert_eq!(Parser::new("   ").next_token(), None);
}

#[test]
fn tokens_outlive_parser() {
    let text = String::from("x y z");
    let mut tokens: Vec<&str> = Vec::new();
    {
        let mut p = Parser::new(&text);
        while let Some(t) = p.next_token() {
            tokens.push(t);
        }
    }
    assert_eq!(tokens, vec!["x", "y", "z"]);
}
