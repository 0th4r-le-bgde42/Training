use r04_ex05::invert;
use std::collections::HashMap;

#[test]
fn basics() {
    let mut m = HashMap::new();
    m.insert("c".to_string(), 1);
    m.insert("a".to_string(), 1);
    m.insert("b".to_string(), 2);
    let inv = invert(&m);
    assert_eq!(inv.len(), 2);
    assert_eq!(inv[&1], vec!["a".to_string(), "c".to_string()]);
    assert_eq!(inv[&2], vec!["b".to_string()]);
}

#[test]
fn empty() {
    assert!(invert(&HashMap::new()).is_empty());
}
