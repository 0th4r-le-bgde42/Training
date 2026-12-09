use r01_ex05::split_halves;

#[test]
fn basics() {
    assert_eq!(
        split_halves(&[1, 2, 3, 4, 5]),
        (&[1, 2][..], &[3, 4, 5][..])
    );
    assert_eq!(split_halves(&[1, 2, 3, 4]), (&[1, 2][..], &[3, 4][..]));
    assert_eq!(split_halves(&[1]), (&[][..], &[1][..]));
    assert_eq!(split_halves(&[]), (&[][..], &[][..]));
}
