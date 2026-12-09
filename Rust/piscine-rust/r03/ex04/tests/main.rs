use r03_ex04::{parse_age, AgeError};

#[test]
fn ok() {
    assert_eq!(parse_age("30").unwrap(), 30);
    assert_eq!(parse_age("0").unwrap(), 0);
    assert_eq!(parse_age("150").unwrap(), 150);
}

#[test]
fn errors() {
    assert!(matches!(parse_age("abc"), Err(AgeError::NotANumber(_))));
    assert!(matches!(parse_age("-1"), Err(AgeError::NotANumber(_))));
    assert!(matches!(parse_age("200"), Err(AgeError::OutOfRange(200))));
}

#[test]
fn traits() {
    assert_eq!(
        parse_age("200").unwrap_err().to_string(),
        "age out of range: 200"
    );
    assert_eq!(parse_age("x").unwrap_err().to_string(), "not a number");

    let e: AgeError = "x".parse::<u8>().unwrap_err().into();
    assert!(matches!(e, AgeError::NotANumber(_)));

    let _boxed: Box<dyn std::error::Error> = Box::new(AgeError::OutOfRange(1));
}
