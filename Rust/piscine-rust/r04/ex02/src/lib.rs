use std::collections::BTreeMap;

pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    let mut res = BTreeMap::new();
    for word in words {
        res.entry(word.len())
            .or_insert_with(Vec::new)
            .push(word.to_string());
    }
    res
}
