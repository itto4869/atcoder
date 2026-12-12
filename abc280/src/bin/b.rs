use itertools::Itertools;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        mut s: [i64; n],
    }
    for i in (1..n).rev() {
        s[i] -= s[i - 1];
    }

    println!("{}", s.iter().format(" "));
}
