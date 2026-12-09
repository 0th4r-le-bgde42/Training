pub fn reverse_words(s: &str) -> String {
    if s.is_empty() {
        return "".to_string();
    }

    let list: Vec<&str> = s.trim().split(' ').rev().collect();
    let mut res = String::from("");
    for item in list {
        if item == " " || item.is_empty() {
            continue;
        }
        res.push_str(item);
        res.push(' ');
    }
    res.trim().to_string()
}
