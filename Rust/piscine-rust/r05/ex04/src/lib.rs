#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

pub fn apply_n<F: Fn(i32) -> i32>(f: F, n: usize, x: i32) -> i32 {
    todo!()
}

pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| todo!()
}
