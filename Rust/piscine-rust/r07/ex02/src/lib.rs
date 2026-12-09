#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

use std::cell::RefCell;

pub struct Account {
    balance: RefCell<i64>,
}

impl Account {
    pub fn new(initial: i64) -> Self {
        todo!()
    }

    pub fn balance(&self) -> i64 {
        todo!()
    }

    pub fn deposit(&self, n: i64) {
        todo!()
    }

    pub fn withdraw(&self, n: i64) -> Result<(), String> {
        todo!()
    }
}
