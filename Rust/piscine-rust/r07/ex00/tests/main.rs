use r07_ex00::List::{self, Cons, Nil};

#[test]
fn from_slice() {
    let l = List::from_slice(&[1, 2, 3]);
    assert_eq!(
        l,
        Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))))
    );
    assert_eq!(List::from_slice(&[]), Nil);
}

#[test]
fn sum_len() {
    let l = List::from_slice(&[1, 2, 3]);
    assert_eq!(l.sum(), 6);
    assert_eq!(l.len(), 3);
    assert_eq!(Nil.sum(), 0);
    assert_eq!(Nil.len(), 0);
}

#[test]
fn push_front() {
    let l = Nil.push_front(4).push_front(5);
    assert!(matches!(l, Cons(5, _)));
    assert_eq!(l.len(), 2);
    assert_eq!(l.sum(), 9);
}
