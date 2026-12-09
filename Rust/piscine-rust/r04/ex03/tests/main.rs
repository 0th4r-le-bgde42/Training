use r04_ex03::sum_even_squares;

#[test]
fn basics() {
    assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 20);
    assert_eq!(sum_even_squares(&[]), 0);
    assert_eq!(sum_even_squares(&[1, 3, 5]), 0);
    assert_eq!(sum_even_squares(&[-2]), 4);
}
