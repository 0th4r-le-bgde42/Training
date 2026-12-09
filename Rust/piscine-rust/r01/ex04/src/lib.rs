pub fn swap_in_place(v: &mut [i32], i: usize, j: usize) -> bool {
    if i >= v.len() || j >= v.len() {
        return false;
    }
    (v[i], v[j]) = (v[j], v[i]);
    true
}
