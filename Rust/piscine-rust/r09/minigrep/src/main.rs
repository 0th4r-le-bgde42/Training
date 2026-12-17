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

    match run(&config) {
        Ok(n) => {
            if n == 0 {
                exit(1)
            }
        }
        Err(msg) => {
            eprintln!("Error: {msg}");
            exit(2)
        }
    }
}
