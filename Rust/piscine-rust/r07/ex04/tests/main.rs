use r07_ex04::Stack;

#[test]
fn ints() {
    let mut s = Stack::new();
    assert!(s.is_empty());
    assert_eq!(s.pop(), None);
    assert_eq!(s.peek(), None);
    s.push(1);
    s.push(2);
    assert_eq!(s.len(), 2);
    assert_eq!(s.peek(), Some(&2));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.pop(), Some(1));
    assert!(s.is_empty());
}

#[test]
fn strings() {
    let mut s: Stack<String> = Stack::new();
    s.push("a".to_string());
    s.push("b".to_string());
    assert_eq!(s.peek().map(|x| x.as_str()), Some("b"));
    assert_eq!(s.pop(), Some("b".to_string()));
    assert_eq!(s.len(), 1);
}
