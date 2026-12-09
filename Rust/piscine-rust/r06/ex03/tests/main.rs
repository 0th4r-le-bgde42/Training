use r06_ex03::pick;

fn items() -> Vec<String> {
    ["apple", "banana", "avocado"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn basics() {
    let v = items();
    assert_eq!(pick(&v, "a"), Some(&v[0]));
    assert_eq!(pick(&v, "b"), Some(&v[1]));
    assert_eq!(pick(&v, "z"), None);
    assert_eq!(pick(&[], "a"), None);
}

#[test]
fn result_outlives_prefix() {
    let v = items();
    let r;
    {
        let prefix = String::from("av");
        r = pick(&v, &prefix);
    }
    assert_eq!(r, Some(&v[2]));
}
