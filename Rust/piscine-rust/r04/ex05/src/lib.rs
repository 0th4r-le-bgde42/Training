use std::collections::HashMap;

pub fn invert(m: &HashMap<String, i32>) -> HashMap<i32, Vec<String>> {
    let mut res: HashMap<i32, Vec<String>> = HashMap::new();
    for (key, value) in m {
        res.entry(*value).or_default().push(key.clone());
    }
    for val in res.values_mut() {
        val.sort();
    }
    res
}
