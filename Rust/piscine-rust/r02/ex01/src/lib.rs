use std::f64::consts::PI;

use crate::Shape::{Circle, Rect, Triangle};

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Triangle { base: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Circle(r) => PI * r * r,
            Rect(w, h) => w * h,
            Triangle { base, height } => (base * height) / 2.0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Circle(_r) => "circle",
            Rect(_w, _h) => "rect",
            Triangle { base: _, height: _ } => "triangle",
        }
    }
}
