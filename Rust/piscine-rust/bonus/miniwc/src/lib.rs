use std::fs::read_to_string;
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
        Counts {
            lines: text.matches("\n").count(),
            words: text.split_whitespace().count(),
            bytes: text.len(),
        }
    }
}

impl Add for Counts {
    type Output = Counts;

    fn add(self, rhs: Self) -> Self::Output {
        Counts {
            lines: self.lines + rhs.lines,
            words: self.words + rhs.words,
            bytes: self.bytes + rhs.bytes,
        }
    }
}

impl Options {
    pub fn parse(args: &[String]) -> Result<(Options, Vec<String>), String> {
        let mut opts = Options {
            lines: false,
            words: false,
            bytes: false,
        };
        let mut any = false;
        let mut files: Vec<String> = Vec::new();

        for arg in args {
            match arg.as_str() {
                "-l" => {
                    opts.lines = true;
                    any = true;
                }
                "-w" => {
                    opts.words = true;
                    any = true;
                }
                "-c" => {
                    opts.bytes = true;
                    any = true;
                }
                s if s.len() > 1 && s.starts_with('-') => {
                    return Err(format!("Unknown option: {s}"))
                }
                _ => files.push(arg.to_string()),
            }
        }

        if !any {
            opts = Options {
                lines: true,
                words: true,
                bytes: true,
            };
        }

        Ok((opts, files))
    }
}

pub fn format_counts(c: &Counts, opts: &Options, label: Option<&str>) -> String {
    let mut res = Vec::new();
    if opts.lines {
        res.push(c.lines.to_string());
    }
    if opts.words {
        res.push(c.words.to_string());
    }
    if opts.bytes {
        res.push(c.bytes.to_string());
    }
    if let Some(name) = label {
        res.push(name.to_string());
    }
    res.join(" ")
}

pub fn run<R: Read, W: Write, E: Write>(
    opts: &Options,
    files: &[String],
    stdin: &mut R,
    out: &mut W,
    err: &mut E,
) -> i32 {
    if files.is_empty() {
        let mut texte = String::new();
        if let Err(e) = stdin.read_to_string(&mut texte) {
            let _ = writeln!(err, "miniwc: stdin: {e}");
            return 1;
        }
        let c = Counts::of(&texte);
        if writeln!(out, "{}", format_counts(&c, opts, None)).is_err() {
            return 1;
        }
        return 0;
    }

    let mut total = Counts::default();
    let mut code = 0;

    for path in files {
        match read_to_string(path) {
            Ok(texte) => {
                let c = Counts::of(&texte);
                total = total + c;
                if writeln!(out, "{}", format_counts(&c, opts, Some(path.as_str()))).is_err() {
                    return 1;
                }
            }
            Err(e) => {
                let _ = writeln!(err, "miniwc: {path}: {e}");
                code = 1;
            }
        }
    }
    if files.len() > 1 && writeln!(out, "{}", format_counts(&total, opts, Some("total"))).is_err() {
        return 1;
    }
    code
}
