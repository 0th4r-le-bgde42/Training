use r02_ex04::Temperature::*;

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn conversions() {
    assert!(approx(Celsius(20.0).to_celsius(), 20.0));
    assert!(approx(Fahrenheit(212.0).to_celsius(), 100.0));
    assert!(approx(Fahrenheit(32.0).to_celsius(), 0.0));
    assert!(approx(Kelvin(0.0).to_celsius(), -273.15));
    assert!(approx(Kelvin(273.15).to_celsius(), 0.0));
}
