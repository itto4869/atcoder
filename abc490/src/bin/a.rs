use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        a: usize,
        b: usize,
        x: usize,
        y: usize,
    }
    let ans = x * a + y * b;
    println!("{}", ans);
}
