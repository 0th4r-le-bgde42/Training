use miniwc::{run, Options};
use std::{
    env::args,
    io::{stderr, stdin, stdout},
    process::exit,
};

fn main() {
    let args: Vec<String> = args().skip(1).collect();

    let (opts, files) = match Options::parse(&args) {
        Ok(r) => r,
        Err(msg) => {
            eprintln!("miniwc: {msg}");
            exit(2)
        }
    };

    let code = run(
        &opts,
        &files,
        &mut stdin().lock(),
        &mut stdout().lock(),
        &mut stderr().lock(),
    );
    exit(code)
}
