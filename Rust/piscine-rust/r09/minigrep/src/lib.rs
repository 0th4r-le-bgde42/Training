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
        Ok(Config { pattern: pos[0].to_string(), path: pos[1].to_string(), ignore_case: ignore, line_numbers: line })
    }
}

pub fn search(content: &str, config: &Config) -> Vec<String> {
    let mut res:Vec<String> = Vec::new();
    for (i, line) in content.lines().enumerate() {
        if line.to_lowercase().contains(&config.pattern) {
            if config.line_numbers {
                res.push(format!("{}:{}", i + 1, line));
            } else {
                res.push(format!("{}", line));
            }
        }
    }
    res
}

pub fn run(config: &Config) -> Result<usize, String> {
    todo!()
}
