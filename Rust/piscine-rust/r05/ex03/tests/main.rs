use r05_ex03::Countdown;

#[test]
fn basics() {
    assert_eq!(Countdown(3).collect::<Vec<_>>(), vec![3, 2, 1]);
    assert_eq!(Countdown(0).count(), 0);
    assert_eq!(Countdown(4).sum::<u32>(), 10);
}

#[test]
fn adaptors() {
    let odd: Vec<u32> = Countdown(5).filter(|x| x % 2 == 1).collect();
    assert_eq!(odd, vec![5, 3, 1]);
}
