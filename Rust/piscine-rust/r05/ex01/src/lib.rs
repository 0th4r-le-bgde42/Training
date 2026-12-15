pub fn largest<T: PartialOrd + Copy>(v: &[T]) -> Option<T> {
    if v.is_empty() {
        return None;
    }
    let mut max = v[0];
    for c in v {
        if c > &max {
            max = *c;
        } else {
            continue;
        }
    }
    Some(max)
}
