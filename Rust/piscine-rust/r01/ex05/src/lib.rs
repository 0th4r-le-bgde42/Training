pub fn split_halves(v: &[i32]) -> (&[i32], &[i32]) {
    v.split_at(v.len() / 2)
}
