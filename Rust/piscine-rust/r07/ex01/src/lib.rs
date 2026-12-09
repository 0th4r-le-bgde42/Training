#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

use std::rc::Rc;

pub fn share(s: &Rc<String>) -> Rc<String> {
    todo!()
}

pub fn count(s: &Rc<String>) -> usize {
    todo!()
}

pub fn clones(s: &Rc<String>, n: usize) -> Vec<Rc<String>> {
    todo!()
}
