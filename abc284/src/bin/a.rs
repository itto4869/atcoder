use itertools::Itertools;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        mut s: [String; n],
    }
    s.reverse();
    println!("{}", s.iter().format("\n"));
}
