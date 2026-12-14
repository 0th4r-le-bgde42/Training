use std::collections::HashMap;

pub fn word_count(s: &str) -> HashMap<String, usize> {
    let mut dict: HashMap<String, usize> = HashMap::new();
    for word in s.split_whitespace() {
        let key = word.to_lowercase();
        let count = dict.entry(key).or_insert(0);
        *count += 1;
    }
    dict
}
