pub fn fib(n: u32) -> u64 {
    match n {
        0 => return 0,
        1 => return 1,
        _ => (),
    }

    let (mut a, mut b, mut i) = (0, 1, 2);

    while i <= n {
        let next = a + b;
        a = b;
        b = next;
        i += 1;
    }

    b
}

pub fn fib_rec(n: u32) -> u64 {
    match n {
        0 => return 0,
        1 => return 1,
        _ => (),
    }

    fib_rec(n - 1) + fib_rec(n - 2)
}
