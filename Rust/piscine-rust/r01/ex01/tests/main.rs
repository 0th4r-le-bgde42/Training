use r01_ex01::append_exclaim;

#[test]
fn basics() {
    let mut s = String::from("hi");
    append_exclaim(&mut s);
    assert_eq!(s, "hi!");
    append_exclaim(&mut s);
    assert_eq!(s, "hi!!");
}
