#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum Redirect {
    Truncate(String),
    Append(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub stdout: Option<Redirect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Exit(i32),
}

// ---------- étape 1

pub fn tokenize(line: &str) -> Result<Vec<String>, String> {
    todo!()
}

// ---------- étape 2

pub fn parse(line: &str) -> Result<Option<Command>, String> {
    todo!()
}

// ---------- étapes 3 et 4

pub struct Shell {
    pub cwd: PathBuf,
    pub last_status: i32,
}

impl Shell {
    pub fn new(cwd: PathBuf) -> Shell {
        todo!()
    }

    pub fn run_line(&mut self, line: &str, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        todo!()
    }
}
