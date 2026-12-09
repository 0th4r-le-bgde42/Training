use r05_ex01::largest;

#[test]
fn generic() {
    assert_eq!(largest(&[1, 5, 3]), Some(5));
    assert_eq!(largest(&[1.5, 0.2]), Some(1.5));
    assert_eq!(largest(&['a', 'z', 'c']), Some('z'));
    assert_eq!(largest::<i32>(&[]), None);
}
