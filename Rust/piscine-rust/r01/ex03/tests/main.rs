use r01_ex03::first_word;

#[test]
fn basics() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("single"), "single");
    assert_eq!(first_word("  lead trail"), "lead");
    assert_eq!(first_word(""), "");
    assert_eq!(first_word("   "), "");
}
