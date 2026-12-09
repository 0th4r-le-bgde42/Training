use r01_ex04::swap_in_place;

#[test]
fn basics() {
    let mut v = [1, 2, 3];
    assert!(swap_in_place(&mut v, 0, 2));
    assert_eq!(v, [3, 2, 1]);
    assert!(swap_in_place(&mut v, 1, 1));
    assert_eq!(v, [3, 2, 1]);
}

#[test]
fn out_of_bounds() {
    let mut v = vec![1, 2, 3];
    assert!(!swap_in_place(&mut v, 0, 3));
    assert!(!swap_in_place(&mut v, 7, 0));
    assert_eq!(v, vec![1, 2, 3]);
}
