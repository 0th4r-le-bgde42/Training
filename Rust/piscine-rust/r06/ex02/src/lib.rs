pub struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Parser<'a> {
        Parser { input }
    }

    pub fn next_token(&mut self) -> Option<&'a str> {
        let rest = self.input.trim_start();
        if rest.is_empty() {
            return None;
        }
        let (word, rest) = rest.split_at(rest.find(char::is_whitespace).unwrap_or(rest.len()));
        self.input = rest;
        Some(word)
    }
}
