use r00_ex06::{fib, fib_rec};

#[test]
fn iterative() {
    assert_eq!(fib(0), 0);
    assert_eq!(fib(1), 1);
    assert_eq!(fib(10), 55);
    assert_eq!(fib(50), 12_586_269_025);
    assert_eq!(fib(90), 2_880_067_194_370_816_120);
}

#[test]
fn recursive() {
    assert_eq!(fib_rec(0), 0);
    assert_eq!(fib_rec(1), 1);
    assert_eq!(fib_rec(20), 6765);
    assert_eq!(fib_rec(25), 75_025);
}
