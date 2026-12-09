pub fn first_word(s: &str) -> &str {
    if s.trim().is_empty() {
        return "";
    }
    let pipi: Vec<&str> = s.split_whitespace().collect();
    pipi[0]
}
