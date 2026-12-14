use crate::Temperature::{Celsius, Fahrenheit, Kelvin};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
    Kelvin(f64),
}

impl Temperature {
    pub fn to_celsius(&self) -> f64 {
        match self {
            Fahrenheit(t) => (t - 32.0) * 5.0 / 9.0,
            Kelvin(t) => t - 273.15,
            Celsius(t) => *t,
        }
    }
}
