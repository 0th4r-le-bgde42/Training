pub fn fizzbuzz(n: u32) -> String {
    if n >= 1 {
        if n.is_multiple_of(15) {
            "FizzBuzz".to_string()
        } else if n.is_multiple_of(3) {
            "Fizz".to_string()
        } else if n.is_multiple_of(5) {
            "Buzz".to_string()
        } else {
            n.to_string()
        }
    } else {
        0.to_string()
    }
}
