use itertools::Itertools;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
    }
    let ans = (0..=n).rev();
    println!("{}", ans.format("\n"));
}
