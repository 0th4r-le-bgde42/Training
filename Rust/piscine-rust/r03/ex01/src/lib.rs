pub fn safe_div(a: i32, b: i32) -> Result<i32, String> {
    match a.checked_div(b) {
        Some(res) => Ok(res),
        None => {
            if b == 0 {
                Err("division by zero".to_string())
            } else {
                Err("overflow".to_string())
            }
        }
    }
}
