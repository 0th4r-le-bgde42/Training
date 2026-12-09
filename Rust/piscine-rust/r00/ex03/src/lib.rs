pub fn collatz(mut n: u64) -> u32 {
    let mut step = 0;
    while n != 1 {
        if n <= 1 {
            return 0;
        } else if n.is_multiple_of(2) {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }
        step += 1;
    }
    step
}
