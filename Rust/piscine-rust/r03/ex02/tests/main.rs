use r03_ex02::{eval, MathError};

#[test]
fn ok() {
    assert_eq!(eval(2, '+', 3), Ok(5));
    assert_eq!(eval(5, '-', 7), Ok(-2));
    assert_eq!(eval(4, '*', 6), Ok(24));
    assert_eq!(eval(7, '/', 2), Ok(3));
}

#[test]
fn errors() {
    assert_eq!(eval(4, '/', 0), Err(MathError::DivByZero));
    assert_eq!(eval(i64::MAX, '+', 1), Err(MathError::Overflow));
    assert_eq!(eval(i64::MIN, '-', 1), Err(MathError::Overflow));
    assert_eq!(eval(i64::MAX, '*', 2), Err(MathError::Overflow));
    assert_eq!(eval(i64::MIN, '/', -1), Err(MathError::Overflow));
    assert_eq!(eval(1, '%', 2), Err(MathError::UnknownOp('%')));
}
