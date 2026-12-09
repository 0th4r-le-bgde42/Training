use r06_ex01::Excerpt;

#[test]
fn basics() {
    assert_eq!(
        Excerpt::first_sentence("Hello world. Bye.").part(),
        "Hello world."
    );
    assert_eq!(Excerpt::first_sentence("no dot").part(), "no dot");
    assert_eq!(Excerpt::first_sentence("").part(), "");
    assert_eq!(Excerpt::first_sentence(".x").part(), ".");
}

#[test]
fn borrows_from_source() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let e = Excerpt::first_sentence(&novel);
    assert_eq!(e.part(), "Call me Ishmael.");
}
