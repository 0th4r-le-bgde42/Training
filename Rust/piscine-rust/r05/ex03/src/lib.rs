// use std::{thread::sleep, time::Duration};

pub struct Countdown(pub u32);

// TODO: impl Iterator for Countdown

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0 {
            0 => None,
            n => {
                self.0 = n - 1;
                Some(n)
            }
        }
    }
}


// fn main() {
//     let c = Countdown(3);

//     for val in c {
//         println!("{val}");
//         sleep(Duration::from_secs(1));
//     }
// }