use r08_ex00::parallel_sum;

#[test]
fn basics() {
    let v: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum(v.clone(), 1), 500_500);
    assert_eq!(parallel_sum(v.clone(), 4), 500_500);
    assert_eq!(parallel_sum(v, 7), 500_500);
}

#[test]
fn edge_cases() {
    assert_eq!(parallel_sum(vec![], 4), 0);
    assert_eq!(parallel_sum(vec![1, 2, 3], 10), 6);
}
