use r04_ex00::word_count;

#[test]
fn basics() {
    let m = word_count("the cat The dog");
    let n = word_count("cat cat cat cat cat dog");
    assert_eq!(m.len(), 3);
    assert_eq!(m["the"], 2);
    assert_eq!(m["cat"], 1);
    assert_eq!(m["dog"], 1);
    assert_eq!(n["cat"], 5);
}

#[test]
fn empty() {
    assert!(word_count("").is_empty());
    assert!(word_count("   ").is_empty());
}
