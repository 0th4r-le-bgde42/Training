use r02_ex01::Shape;
use std::f64::consts::PI;

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn areas() {
    assert!(approx(Shape::Circle(1.0).area(), PI));
    assert!(approx(Shape::Circle(2.0).area(), 4.0 * PI));
    assert!(approx(Shape::Rect(2.0, 3.5).area(), 7.0));
    assert!(approx(
        Shape::Triangle {
            base: 4.0,
            height: 3.0
        }
        .area(),
        6.0
    ));
}

#[test]
fn names() {
    assert_eq!(Shape::Circle(1.0).name(), "circle");
    assert_eq!(Shape::Rect(1.0, 1.0).name(), "rect");
    assert_eq!(
        Shape::Triangle {
            base: 1.0,
            height: 1.0
        }
        .name(),
        "triangle"
    );
}
