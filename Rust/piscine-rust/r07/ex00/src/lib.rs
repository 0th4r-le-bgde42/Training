#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    pub fn from_slice(v: &[i32]) -> List {
        match v.split_first() {
            None => List::Nil,
            Some((premier, reste)) => List::Cons(*premier, Box::new(List::from_slice(reste))),
        }
    }

    pub fn sum(&self) -> i32 {
        match self {
            List::Nil => 0,
            List::Cons(val, rest) => *val + rest.sum(),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            List::Nil => 0,
            List::Cons(_, rest) => 1 + rest.len(),
        }
    }

    pub fn push_front(self, x: i32) -> List {
        List::Cons(x, Box::new(self))
    }

    pub fn is_empty(&self) -> bool {
        match self {
            List::Nil => true,
            List::Cons(_, _) => false,
        }
    }
}
