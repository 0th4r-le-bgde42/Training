use r00_ex05::min_max;

#[test]
fn basics() {
    assert_eq!(min_max(&[]), None);
    assert_eq!(min_max(&[5]), Some((5, 5)));
    assert_eq!(min_max(&[3, -1, 9, 4]), Some((-1, 9)));
    assert_eq!(min_max(&[i32::MIN, i32::MAX]), Some((i32::MIN, i32::MAX)));
}
