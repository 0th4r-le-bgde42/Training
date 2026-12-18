use std::fs::read_to_string;

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub pattern: String,
    pub paths: Vec<String>,
    pub ignore_case: bool,
    pub line_numbers: bool,
    pub invert: bool,
    pub count_only: bool,
}

pub struct Report {
    pub selected: usize,
    pub errors: usize,
}

impl Config {
    pub fn parse(args: &[String]) -> Result<Config, String> {
        let mut ignore = false;
        let mut line = false;
        let mut vert = false;
        let mut c_only = false;
        let mut pos: Vec<&String> = Vec::new();

        for arg in args {
            match arg.as_str() {
                "-i" => ignore = true,
                "-n" => line = true,
                "-v" => vert = true,
                "-c" => c_only = true,
                s if s.starts_with('-') => return Err(format!("option inconnue: {s}")),
                _ => pos.push(arg),
            }
        }
        if pos.len() < 2 {
            return Err("expected 2 arguments (pattern and path)".to_string());
        }
        Ok(Config {
            pattern: pos[0].to_string(),
            paths: pos[1..].iter().map(|s| s.to_string()).collect(),
            ignore_case: ignore,
            line_numbers: line,
            invert: vert,
            count_only: c_only,
        })
    }
}

pub fn search(content: &str, config: &Config) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();
    let valid_pattern = if config.ignore_case {
        config.pattern.to_lowercase()
    } else {
        config.pattern.clone()
    };
    for (i, line) in content.lines().enumerate() {
        let valid_line = if config.ignore_case {
            line.to_lowercase()
        } else {
            line.to_string()
        };
        let contains = valid_line.contains(&valid_pattern);
        if contains != config.invert {
            res.push(if config.line_numbers {
                format!("{}:{}", i + 1, line)
            } else {
                line.to_string()
            });
        }
    }
    res
}

pub fn run(config: &Config) -> Report {
    let many = config.paths.len() > 1;
    let mut report = Report {
        selected: 0,
        errors: 0,
    };

    for path in &config.paths {
        match read_to_string(path) {
            Ok(content) => {
                let lines = search(&content, config);
                report.selected += lines.len();
                let prefix = if many {
                    format!("{path}:")
                } else {
                    String::new()
                };
                if config.count_only {
                    println!("{prefix}{}", lines.len())
                } else {
                    for line in &lines {
                        println!("{prefix}{line}");
                    }
                }
            }
            Err(e) => {
                eprintln!("impossible to read {path}: {e}");
                report.errors += 1;
            }
        }
    }
    report
}
