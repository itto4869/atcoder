use std::collections::HashSet;

use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
    }
    let mut set = HashSet::new();
    for _ in 0..m {
        input! {
            a: usize,
            b: usize,
        }
        set.insert((a.min(b), a.max(b)));
    }

    println!("{}", set.len());
}
