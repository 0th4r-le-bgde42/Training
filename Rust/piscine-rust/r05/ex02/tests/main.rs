use r05_ex02::Point;

#[test]
fn display() {
    assert_eq!(format!("{}", Point { x: 1, y: 2 }), "(1, 2)");
    assert_eq!(Point { x: -3, y: 0 }.to_string(), "(-3, 0)");
}

#[test]
fn add() {
    let p = Point { x: 1, y: 2 } + Point { x: 3, y: 4 };
    assert_eq!(p, Point { x: 4, y: 6 });
}

#[test]
fn from() {
    assert_eq!(Point::from((1, 2)), Point { x: 1, y: 2 });
    let p: Point = (5, 6).into();
    assert_eq!(p, Point { x: 5, y: 6 });
}
