use std::rc::Rc;

pub fn share(s: &Rc<String>) -> Rc<String> {
    Rc::clone(s)
}

pub fn count(s: &Rc<String>) -> usize {
    Rc::strong_count(s)
}

pub fn clones(s: &Rc<String>, n: usize) -> Vec<Rc<String>> {
    // let mut v = Vec::new();
    // for _ in 0..n {
    //     v.push(Rc::clone(s));
    // }
    // v
    vec![Rc::clone(s); n]
}
