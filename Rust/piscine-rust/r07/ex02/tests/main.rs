use r07_ex02::Account;
use std::rc::Rc;

#[test]
fn basics() {
    let a = Account::new(100);
    assert_eq!(a.balance(), 100);
    a.deposit(50);
    assert_eq!(a.balance(), 150);
    assert_eq!(a.withdraw(30), Ok(()));
    assert_eq!(a.balance(), 120);
}

#[test]
fn insufficient() {
    let a = Account::new(10);
    assert_eq!(a.withdraw(11), Err("insufficient funds".to_string()));
    assert_eq!(a.balance(), 10);
}

#[test]
fn shared_ownership() {
    let a = Rc::new(Account::new(0));
    let b = Rc::clone(&a);
    b.deposit(5);
    a.deposit(5);
    assert_eq!(a.balance(), 10);
    assert_eq!(b.balance(), 10);
}
