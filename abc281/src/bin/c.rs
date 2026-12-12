use cp_data_structure::prefix_sum::prefix_sum;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        t: usize,
        a: [usize; n],
    }
    let psum = prefix_sum(&a);
    let sum_a = psum[n];
    let t = t % sum_a;
    let idx = psum.partition_point(|&x| x < t);
    let d = t - psum[idx - 1];
    println!("{} {}", idx, d);
}
