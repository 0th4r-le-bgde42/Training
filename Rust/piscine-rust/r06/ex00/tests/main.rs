use r06_ex00::longest;

#[test]
fn basics() {
    assert_eq!(longest("hello", "hi"), "hello");
    assert_eq!(longest("a", "bcd"), "bcd");
}

#[test]
fn tie_returns_first() {
    let a = String::from("abc");
    let b = String::from("xyz");
    assert_eq!(longest(&a, &b).as_ptr(), a.as_ptr());
}
