use std::env::args;

use minigrep::Config;

fn main() {
    let args: Vec<String> = args().skip(1).collect();
    let _ = Config::parse(&args);
}
