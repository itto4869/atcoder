use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        a: usize,
        b: usize,
    }
    if (a * 254) > (b * 100) {
        println!("A");
    } else {
        println!("B");
    }
}
