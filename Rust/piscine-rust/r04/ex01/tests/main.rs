use r04_ex01::dedup_sorted;

#[test]
fn basics() {
    assert_eq!(dedup_sorted(vec![3, 1, 2, 3, 1]), vec![1, 2, 3]);
    assert_eq!(dedup_sorted(vec![]), vec![]);
    assert_eq!(dedup_sorted(vec![5, 5, 5]), vec![5]);
    assert_eq!(dedup_sorted(vec![-1, 0, -1]), vec![-1, 0]);
}
