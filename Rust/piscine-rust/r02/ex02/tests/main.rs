use r02_ex02::{run, Command::*};

#[test]
fn basics() {
    assert_eq!(run(&[]), vec![]);
    assert_eq!(run(&[Push(1), Push(2), Add]), vec![3]);
    assert_eq!(run(&[Push(5), Dup]), vec![5, 5]);
    assert_eq!(run(&[Push(1), Push(2), Push(3), Pop, Add]), vec![3]);
}

#[test]
fn ignored_commands() {
    assert_eq!(run(&[Pop, Dup, Add]), vec![]);
    assert_eq!(run(&[Push(1), Add]), vec![1]);
}
