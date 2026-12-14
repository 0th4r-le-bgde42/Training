pub fn parse_positive(s: &str) -> Option<u32> {
    // let n = s.parse().ok()?;
    // if n > 0 {
    //     Some(n)
    // } else {
    //     None
    // }

    let n = match s.parse::<u32>() {
        Ok(val) => val,
        Err(_) => return None,
    };
    Some(n)
}
