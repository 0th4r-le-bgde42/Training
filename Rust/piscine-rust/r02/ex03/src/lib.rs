// use std::{thread::sleep, time::Duration};

use crate::TrafficLight::{Green, Red, Yellow};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrafficLight {
    Red,
    Green,
    Yellow,
}

impl TrafficLight {
    pub fn next(self) -> TrafficLight {
        match self {
            Red => Green,
            Green => Yellow,
            Yellow => Red,
        }
    }

    pub fn duration_secs(&self) -> u32 {
        match self {
            Red => 30,
            Green => 25,
            Yellow => 5,
        }
    }

    pub fn color(&self) -> &str {
        match self {
            Red => "\x1b[31m",
            Green => "\x1b[32m",
            Yellow => "\x1b[33m",
        }
    }
}

// fn main() {
//     let mut light = TrafficLight::Green;
//     let reset = "\x1b[0m";
//     let mut i = 0;
//     while i < 9 {
//         let mut remain = light.duration_secs();
//         println!("{}{:?}{}", light.color(), light, reset);
//         while remain != 0 {
//             println!("remaining time: {}{:?}{}", light.color(), remain, reset);
//             sleep(Duration::from_secs(1));
//             remain -= 1;
//         }
//         light = light.next();
//         i += 1;
//     }
// }