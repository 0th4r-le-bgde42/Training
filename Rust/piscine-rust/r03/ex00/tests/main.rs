use r03_ex00::parse_positive;

#[test]
fn basics() {
    assert_eq!(parse_positive("42"), Some(42));
    assert_eq!(parse_positive("0"), None);
    assert_eq!(parse_positive("-3"), None);
    assert_eq!(parse_positive("abc"), None);
    assert_eq!(parse_positive(""), None);
    assert_eq!(parse_positive(" 7"), None);
}
