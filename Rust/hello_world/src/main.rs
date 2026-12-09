fn main() {
    println!("Hello, world!");
    let data = vec![1, 2, 3];
    let closure = move || println!("captured {data:?} by value");
}