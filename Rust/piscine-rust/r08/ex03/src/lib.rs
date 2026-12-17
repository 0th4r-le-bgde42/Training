use std::{collections::HashMap, thread};

pub fn word_count_parallel(texts: Vec<String>) -> HashMap<String, usize> {
    let mut handles = Vec::new();

    for text in texts {
        handles.push(thread::spawn(move || {
            let mut dict = HashMap::new();
            for word in text.split_whitespace() {
                let key = word.to_lowercase();
                let count = dict.entry(key).or_insert(0);
                *count += 1;
            }
            dict
        }));
    }

    let mut total = HashMap::new();
    for h in handles {
        match h.join() {
            Ok(carte) => {
                for (mot, n) in carte {
                    *total.entry(mot).or_insert(0) += n;
                }
            }
            Err(_) => panic!("Some error"),
        }
    }
    total
}
