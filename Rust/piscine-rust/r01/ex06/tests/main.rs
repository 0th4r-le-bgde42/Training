use r01_ex06::reverse_words;

#[test]
fn basics() {
    assert_eq!(reverse_words("hello big world"), "world big hello");
    assert_eq!(reverse_words("  a   b "), "b a");
    assert_eq!(reverse_words("solo"), "solo");
    assert_eq!(reverse_words(""), "");
}
