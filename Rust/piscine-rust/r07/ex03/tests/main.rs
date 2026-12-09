use r07_ex03::geometry;
use r07_ex03::geometry::area;

#[test]
fn areas() {
    assert_eq!(area::square(3.0), 9.0);
    assert_eq!(area::rect(2.0, 3.5), 7.0);
}

#[test]
fn perimeter() {
    assert_eq!(geometry::perimeter::square(2.0), 8.0);
}

#[test]
fn describe() {
    assert_eq!(geometry::describe_square(2.0), "side=2 area=4 perimeter=8");
}
