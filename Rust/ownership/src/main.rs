fn main() {
    let mut s = String::from("hello");
    println!("{s}");
    s.push_str(", world!");
    println!("{s}\n");

    let s1 = String::from("hello");
    let s2 = s1.clone(); // -> error car s1 et s2 pointe vers la meme valeur, double free, use .clone()
    println!("{s1}, world!\n");

    let mut s3 = String::from("hello");
    s3 = String::from("ahoy");

    println!("{s3}, world!")
}
