use r08_ex02::counter;

#[test]
fn basics() {
    assert_eq!(counter(8, 1000), 8000);
    assert_eq!(counter(1, 10), 10);
    assert_eq!(counter(0, 10), 0);
    assert_eq!(counter(5, 0), 0);
}
