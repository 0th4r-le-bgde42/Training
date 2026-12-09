use r05_ex04::{apply_n, make_adder};

#[test]
fn apply() {
    assert_eq!(apply_n(|x| x + 2, 3, 0), 6);
    assert_eq!(apply_n(|x| x * 2, 5, 1), 32);
    assert_eq!(apply_n(|x| x + 1, 0, 42), 42);
}

#[test]
fn adder() {
    let add5 = make_adder(5);
    assert_eq!(add5(10), 15);
    assert_eq!(add5(-5), 0);
    assert_eq!(apply_n(make_adder(3), 4, 0), 12);
}
