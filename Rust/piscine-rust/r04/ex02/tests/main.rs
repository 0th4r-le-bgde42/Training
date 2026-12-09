use r04_ex02::group_by_len;
use std::collections::BTreeMap;

#[test]
fn basics() {
    let got = group_by_len(&["a", "bb", "c", "dd", "eee"]);
    let mut want = BTreeMap::new();
    want.insert(1, vec!["a".to_string(), "c".to_string()]);
    want.insert(2, vec!["bb".to_string(), "dd".to_string()]);
    want.insert(3, vec!["eee".to_string()]);
    assert_eq!(got, want);
}

#[test]
fn empty() {
    assert!(group_by_len(&[]).is_empty());
}
