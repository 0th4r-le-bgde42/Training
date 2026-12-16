pub mod geometry {

    pub mod area {
        pub fn square(side: f64) -> f64 {
            side * side
        }

        pub fn rect(w: f64, h: f64) -> f64 {
            w * h
        }
    }

    pub mod perimeter {
        pub fn square(side: f64) -> f64 {
            4.0 * side
        }
    }

    pub fn describe_square(side: f64) -> String {
        format!(
            "side={side} area={} perimeter={}",
            area::square(side),
            perimeter::square(side)
        )
    }
}
