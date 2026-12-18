use std::{env::args, process::exit};

use minigrep::{run, Config};

fn main() {
    let args: Vec<String> = args().skip(1).collect();

    let config = match Config::parse(&args) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("Error: {msg}");
            exit(2)
        }
    };

    let report = run(&config);
    if report.errors > 0 {
        exit(2)
    }
    if report.selected == 0 {
        exit(1)
    }
}
