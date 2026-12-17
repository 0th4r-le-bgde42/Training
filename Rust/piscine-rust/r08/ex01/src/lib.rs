use std::{sync::mpsc, thread};

pub fn channel_squares(n: u32) -> Vec<u32> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for i in 1..=n {
            // tx.send(i * i).unwrap_or_default();
            let _ = tx.send(i * i);
        }
    });

    let mut res = Vec::new();
    for x in rx {
        res.push(x);
    }
    res
}
