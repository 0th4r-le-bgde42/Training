use core::fmt;
use std::num::ParseIntError;

use crate::AgeError::{NotANumber, OutOfRange};

#[derive(Debug)]
pub enum AgeError {
    NotANumber(ParseIntError),
    OutOfRange(u32),
}

impl From<ParseIntError> for AgeError {
    fn from(err: ParseIntError) -> Self {
        AgeError::NotANumber(err)
    }
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NotANumber(_) => write!(f, "not a number"),
            OutOfRange(n) => write!(f, "age out of range: {n}"),
        }
    }
}

impl std::error::Error for AgeError {}

// TODO: impl Display, From<ParseIntError> et std::error::Error pour AgeError

pub fn parse_age(s: &str) -> Result<u8, AgeError> {
    let n: u32 = s.parse()?;
    if n > 150 {
        return Err(OutOfRange(n));
    }
    Ok(n as u8)
}
