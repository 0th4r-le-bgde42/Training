use r02_ex00::Rectangle;

#[test]
fn basics() {
    let r = Rectangle::new(8, 7);
    assert_eq!(r.width, 8);
    assert_eq!(r.height, 7);
    assert_eq!(r.area(), 56);
    assert_eq!(r.perimeter(), 30);
    assert!(!r.is_square());
    assert!(Rectangle::new(3, 3).is_square());
}

#[test]
fn can_hold() {
    let big = Rectangle::new(8, 7);
    assert!(big.can_hold(&Rectangle::new(5, 1)));
    assert!(!big.can_hold(&Rectangle::new(8, 1)));
    assert!(!Rectangle::new(1, 1).can_hold(&big));
}
