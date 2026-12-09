use r00_ex04::swap_pair;

#[test]
fn basics() {
    assert_eq!(swap_pair((1, "a".to_string())), ("a".to_string(), 1));
    assert_eq!(swap_pair((-7, String::new())), (String::new(), -7));
}
