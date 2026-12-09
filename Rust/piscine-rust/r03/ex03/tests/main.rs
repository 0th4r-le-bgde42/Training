use r03_ex03::sum_strs;

#[test]
fn basics() {
    assert_eq!(sum_strs(&["1", "2", "3"]), Ok(6));
    assert_eq!(sum_strs(&["-5", "5"]), Ok(0));
    assert_eq!(sum_strs(&[]), Ok(0));
}

#[test]
fn errors() {
    assert!(sum_strs(&["1", "x"]).is_err());
    assert!(sum_strs(&[""]).is_err());
}
