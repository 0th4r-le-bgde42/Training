use r04_ex04::top_n;

#[test]
fn basics() {
    assert_eq!(top_n(&[5, 1, 9, 3], 2), vec![9, 5]);
    assert_eq!(top_n(&[1, 2], 5), vec![2, 1]);
    assert_eq!(top_n(&[], 3), vec![]);
    assert_eq!(top_n(&[4, 4, 1], 2), vec![4, 4]);
    assert_eq!(top_n(&[1, 2, 3], 0), vec![]);
}
