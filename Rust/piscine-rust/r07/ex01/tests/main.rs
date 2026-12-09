use r07_ex01::{clones, count, share};
use std::rc::Rc;

#[test]
fn share_and_count() {
    let a = Rc::new(String::from("x"));
    assert_eq!(count(&a), 1);
    let b = share(&a);
    assert_eq!(count(&a), 2);
    assert!(Rc::ptr_eq(&a, &b));
    drop(b);
    assert_eq!(count(&a), 1);
}

#[test]
fn many() {
    let a = Rc::new(String::from("shared"));
    let v = clones(&a, 4);
    assert_eq!(v.len(), 4);
    assert_eq!(count(&a), 5);
    assert!(v.iter().all(|r| Rc::ptr_eq(r, &a)));
    drop(v);
    assert_eq!(count(&a), 1);
}
