#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

use std::io::{Read, Write};
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub lines: bool,
    pub words: bool,
    pub bytes: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

impl Counts {
    pub fn of(text: &str) -> Counts {
        todo!()
    }
}

// TODO: impl Add for Counts

impl Options {
    pub fn parse(args: &[String]) -> Result<(Options, Vec<String>), String> {
        todo!()
    }
}

pub fn format_counts(c: &Counts, opts: &Options, label: Option<&str>) -> String {
    todo!()
}

pub fn run<R: Read, W: Write, E: Write>(
    opts: &Options,
    files: &[String],
    stdin: &mut R,
    out: &mut W,
    err: &mut E,
) -> i32 {
    todo!()
}
