use r01_ex00::longest_word;

#[test]
fn basics() {
    assert_eq!(longest_word("a bb ccc dd"), "ccc");
    assert_eq!(longest_word("one two"), "one");
    assert_eq!(longest_word("  spaced   out "), "spaced");
    assert_eq!(longest_word(""), "");
}
