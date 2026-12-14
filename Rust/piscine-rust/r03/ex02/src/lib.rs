use crate::MathError::{DivByZero, Overflow, UnknownOp};

#[derive(Debug, PartialEq)]
pub enum MathError {
    DivByZero,
    Overflow,
    UnknownOp(char),
}

pub fn eval(a: i64, op: char, b: i64) -> Result<i64, MathError> {
    match op {
        '+' => match a.checked_add(b) {
            Some(res) => Ok(res),
            None => Err(Overflow),
        },
        '-' => match a.checked_sub(b) {
            Some(res) => Ok(res),
            None => Err(Overflow),
        },
        '*' => match a.checked_mul(b) {
            Some(res) => Ok(res),
            None => Err(Overflow),
        },
        '/' => match a.checked_div(b) {
            Some(res) => Ok(res),
            None => {
                if b == 0 {
                    Err(DivByZero)
                } else {
                    Err(Overflow)
                }
            }
        },
        _ => Err(UnknownOp(op)),
    }
}
