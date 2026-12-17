use std::{
    sync::{Arc, Mutex},
    thread,
};

pub fn counter(n_threads: usize, incr: usize) -> usize {
    let gunter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..n_threads {
        let clone = Arc::clone(&gunter);
        handles.push(thread::spawn(move || {
            for _ in 0..incr {
                if let Ok(mut guard) = clone.lock() {
                    *guard += 1;
                }
            }
        }));
    }

    for h in handles {
        if h.join().is_err() {
            panic!("thread failed");
        }
    }

    let total = match gunter.lock() {
        Ok(guard) => *guard,
        Err(_) => panic!("some error append"),
    };
    total
}
