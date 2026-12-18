#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Dir,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub root: PathBuf,
    pub name: Option<String>,
    pub kind: Option<Kind>,
}

impl Config {
    pub fn parse(args: &[String]) -> Result<Config, String> {
        todo!()
    }
}

pub fn find(config: &Config) -> Result<Vec<PathBuf>, String> {
    todo!()
}
