pub fn sum_strs(v: &[&str]) -> Result<i32, std::num::ParseIntError> {
    let mut total = 0;

    for s in v {
        let n: i32 = s.parse()?;
        total += n
    }
    Ok(total)
}
