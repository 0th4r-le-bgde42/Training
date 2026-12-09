use r01_ex02::consume_len;

#[test]
fn basics() {
    assert_eq!(consume_len("abc".to_string()), ("abc".to_string(), 3));
    assert_eq!(consume_len(String::new()), (String::new(), 0));
    assert_eq!(consume_len("é".to_string()), ("é".to_string(), 2));
}
