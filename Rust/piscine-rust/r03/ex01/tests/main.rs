use r03_ex01::safe_div;

#[test]
fn basics() {
    assert_eq!(safe_div(10, 2), Ok(5));
    assert_eq!(safe_div(7, 2), Ok(3));
    assert_eq!(safe_div(-9, 3), Ok(-3));
}

#[test]
fn errors() {
    assert_eq!(safe_div(1, 0), Err("division by zero".to_string()));
    assert_eq!(safe_div(i32::MIN, -1), Err("overflow".to_string()));
}
