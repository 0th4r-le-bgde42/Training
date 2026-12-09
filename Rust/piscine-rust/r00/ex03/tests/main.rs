use r00_ex03::collatz;

#[test]
fn basics() {
    assert_eq!(collatz(0), 0);
    assert_eq!(collatz(1), 0);
    assert_eq!(collatz(2), 1);
    assert_eq!(collatz(3), 7);
    assert_eq!(collatz(6), 8);
    assert_eq!(collatz(27), 111);
}
