use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        s1: String,
        v1: usize,
        s2: String,
        v2: usize,
    }
    if v1 > v2 {
        println!("{}", s1);
    } else if v1 < v2 {
        println!("{}", s2);
    } else {
        println!("DRAW");
    }
}
