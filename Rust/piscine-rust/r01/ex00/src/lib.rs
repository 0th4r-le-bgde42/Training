pub fn longest_word(s: &str) -> &str {
    if s.is_empty() {
        return "";
    }

    let words = s.split(" ");
    let mut longest = "";
    for word in words {
        if word.len() > longest.len() {
            longest = word
        }
    }
    longest
}
