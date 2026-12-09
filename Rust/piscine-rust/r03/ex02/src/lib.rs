#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

#[derive(Debug, PartialEq)]
pub enum MathError {
    DivByZero,
    Overflow,
    UnknownOp(char),
}

pub fn eval(a: i64, op: char, b: i64) -> Result<i64, MathError> {
    todo!()
}
