#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

use std::num::ParseIntError;

#[derive(Debug)]
pub enum AgeError {
    NotANumber(ParseIntError),
    OutOfRange(u32),
}

// TODO: impl Display, From<ParseIntError> et std::error::Error pour AgeError

pub fn parse_age(s: &str) -> Result<u8, AgeError> {
    todo!()
}
