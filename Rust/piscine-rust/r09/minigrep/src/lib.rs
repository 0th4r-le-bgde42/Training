use std::fs::read_to_string;

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub pattern: String,
    pub path: String,
    pub ignore_case: bool,
    pub line_numbers: bool,
}

impl Config {
    pub fn parse(args: &[String]) -> Result<Config, String> {
        let mut ignore = false;
        let mut line = false;
        let mut pos: Vec<&String> = Vec::new();

        for arg in args {
            match arg.as_str() {
                "-i" => ignore = true,
                "-n" => line = true,
                s if s.starts_with('-') => return Err(format!("option inconnue: {s}")),
                _ => pos.push(arg),
            }
        }
        if pos.len() != 2 {
            return Err("expected 2 arguments (pattern and path)".to_string());
        }
        Ok(Config {
            pattern: pos[0].to_string(),
            path: pos[1].to_string(),
            ignore_case: ignore,
            line_numbers: line,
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
        if valid_line.contains(&valid_pattern) {
            res.push(if config.line_numbers {
                format!("{}:{}", i + 1, line)
            } else {
                line.to_string()
            });
        }
    }
    res
}

pub fn run(config: &Config) -> Result<usize, String> {
    let content = read_to_string(&config.path)
        .map_err(|e| format!("impossible to read {}: {e}", config.path))?;
    let lines = search(&content, config);
    for line in &lines {
        println!("{line}");
    }
    Ok(lines.len())
}
