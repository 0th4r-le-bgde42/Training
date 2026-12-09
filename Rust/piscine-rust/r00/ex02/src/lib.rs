pub fn is_prime(n: u64) -> bool {
    let u: f64 = n as f64;
    let rec = u.sqrt();
    if n <= 1 || n.is_multiple_of(2) && n > 2 {
        false
    } else {
        let mut i: u64 = 3;
        while i <= rec as u64 {
            if n.is_multiple_of(i) {
                return false;
            }
            i += 1;
        }
        true
    }
}
