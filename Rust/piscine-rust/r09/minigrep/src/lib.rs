#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub pattern: String,
    pub path: String,
    pub ignore_case: bool,
    pub line_numbers: bool,
}

impl Config {
    pub fn parse(args: &[String]) -> Result<Config, String> {
        todo!()
    }
}

pub fn search(content: &str, config: &Config) -> Vec<String> {
    todo!()
}

pub fn run(config: &Config) -> Result<usize, String> {
    todo!()
}
