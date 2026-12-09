use r08_ex03::word_count_parallel;

#[test]
fn basics() {
    let m = word_count_parallel(vec!["a b A".to_string(), "b c".to_string()]);
    assert_eq!(m.len(), 3);
    assert_eq!(m["a"], 2);
    assert_eq!(m["b"], 2);
    assert_eq!(m["c"], 1);
}

#[test]
fn empty() {
    assert!(word_count_parallel(vec![]).is_empty());
    assert!(word_count_parallel(vec![String::new()]).is_empty());
}
