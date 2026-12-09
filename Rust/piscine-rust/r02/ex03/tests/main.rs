use r02_ex03::TrafficLight::*;

#[test]
fn cycle() {
    assert_eq!(Red.next(), Green);
    assert_eq!(Green.next(), Yellow);
    assert_eq!(Yellow.next(), Red);
    assert_eq!(Red.next().next().next(), Red);
}

#[test]
fn durations() {
    assert_eq!(Red.duration_secs(), 30);
    assert_eq!(Green.duration_secs(), 25);
    assert_eq!(Yellow.duration_secs(), 5);
}
