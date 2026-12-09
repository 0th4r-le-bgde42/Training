use r08_ex01::channel_squares;

#[test]
fn basics() {
    assert_eq!(channel_squares(4), vec![1, 4, 9, 16]);
    assert_eq!(channel_squares(1), vec![1]);
    assert_eq!(channel_squares(0), vec![]);
}
