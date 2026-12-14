use std::collections::HashSet;
// use std::collections::BTreeSet;

pub fn dedup_sorted(v: Vec<i32>) -> Vec<i32> {
    // let tmp: BTreeSet<i32> = v.into_iter().collect();
    // tmp.into_iter().collect()

    let set: HashSet<i32> = v.into_iter().collect();
    let mut out: Vec<i32> = set.into_iter().collect();
    out.sort();
    out
}
