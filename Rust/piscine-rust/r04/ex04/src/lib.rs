pub fn top_n(v: &[i32], n: usize) -> Vec<i32> {
    let mut res: Vec<i32> = v.to_vec();
    res.sort_by(|a, b| b.cmp(a));
    res.into_iter().take(n).collect()
}
