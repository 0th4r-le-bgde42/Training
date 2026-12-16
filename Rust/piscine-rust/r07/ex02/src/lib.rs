use std::cell::RefCell;

pub struct Account {
    balance: RefCell<i64>,
}

impl Account {
    pub fn new(initial: i64) -> Self {
        let balance = RefCell::new(initial);
        Account { balance }
    }

    pub fn balance(&self) -> i64 {
        *self.balance.borrow()
    }

    pub fn deposit(&self, n: i64) {
        *self.balance.borrow_mut() += n
    }

    pub fn withdraw(&self, n: i64) -> Result<(), String> {
        if self.balance() < n {
            Err("insufficient funds".to_string())
        } else {
            *self.balance.borrow_mut() -= n;
            Ok(())
        }
    }
}
