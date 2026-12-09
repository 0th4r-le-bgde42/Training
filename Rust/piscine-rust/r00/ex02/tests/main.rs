use r00_ex02::is_prime;

#[test]
fn small() {
    assert!(!is_prime(0));
    assert!(!is_prime(1));
    assert!(is_prime(2));
    assert!(is_prime(3));
    assert!(!is_prime(4));
    assert!(is_prime(97));
    assert!(!is_prime(100));
}

#[test]
fn big() {
    assert!(is_prime(1_000_000_007));
    assert!(!is_prime(1_000_000_008));
    assert!(!is_prime(3_000_000_021));
}
