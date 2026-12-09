use r00_ex00::add;

#[test]
fn basics() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(add(-1, 1), 0);
    assert_eq!(add(i32::MAX - 1, 1), i32::MAX);
}
