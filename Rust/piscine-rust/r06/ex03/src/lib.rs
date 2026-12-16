pub fn pick<'a>(items: &'a [String], prefix: &str) -> Option<&'a String> {
    if items.is_empty() || prefix.is_empty() {
        return None;
    }

    items.iter().find(|word| word.starts_with(prefix))
}
