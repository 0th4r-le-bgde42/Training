use r00_ex07::triangle;

#[test]
fn basics() {
    assert_eq!(triangle(0), "");
    assert_eq!(triangle(1), "*\n");
    assert_eq!(triangle(3), "*\n**\n***\n");
}
