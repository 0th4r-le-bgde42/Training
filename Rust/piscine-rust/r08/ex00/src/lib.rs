use std::thread;

pub fn parallel_sum(v: Vec<u64>, n_threads: usize) -> u64 {
    if v.is_empty() {
        return 0;
    }

    let slice_size = v.len().div_ceil(n_threads);

    let mut handles = Vec::new();
    for chunk in v.chunks(slice_size) {
        let c = chunk.to_vec();
        handles.push(thread::spawn(move || c.iter().sum::<u64>()));
    }

    let mut total = 0;
    for h in handles {
        match h.join() {
            Ok(somme) => total += somme,
            Err(_) => panic!("thread failed"),
        }
    }
    total
}
