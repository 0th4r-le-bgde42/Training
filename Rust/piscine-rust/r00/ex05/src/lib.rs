pub fn min_max(arr: &[i32]) -> Option<(i32, i32)> {
    if arr.is_empty() {
        return None;
    }
    let mut max = arr[0];
    let mut min = arr[0];

    for &item in arr.iter() {
        if item <= min {
            min = item;
        } else if item >= max {
            max = item;
        }
    }
    Some((min, max))
}
