#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    pub fn from_slice(v: &[i32]) -> List {
        todo!()
    }

    pub fn sum(&self) -> i32 {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn push_front(self, x: i32) -> List {
        todo!()
    }
}
