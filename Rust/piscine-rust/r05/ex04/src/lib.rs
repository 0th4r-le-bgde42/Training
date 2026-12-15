pub fn apply_n<F: Fn(i32) -> i32>(f: F, n: usize, x: i32) -> i32 {
    if n == 0 {
        return x;
    }
    let mut val = x;
    for _ in 0..n {
        val = f(val);
    }
    val
}

pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
