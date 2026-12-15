pub struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn first_sentence(text: &'a str) -> Excerpt<'a> {
        let c = text.find('.');
        let res = match c {
            Some(c) => &text[..c + 1],
            None => text,
        };
        Excerpt { text: res }
    }

    pub fn part(&self) -> &str {
        self.text
    }
}
