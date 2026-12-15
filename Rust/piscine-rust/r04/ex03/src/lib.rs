pub fn sum_even_squares(v: &[i32]) -> i32 {
    v.iter().filter(|x| *x % 2 == 0).map(|f| f * f).sum()
}
