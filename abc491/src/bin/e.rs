use cp_data_structure::prefix_sum::prefix_sum;
use itertools::Itertools;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        lr: [(Usize1, Usize1); n],
    }
    let mut lsum = vec![0; 2 * n + 1];
    let mut rsum = vec![0; 2 * n + 1];
    for &(l, r) in &lr {
        lsum[l] += 1;
        rsum[r] += 1;
    }

    let plsum = prefix_sum(&lsum);
    let prsum = prefix_sum(&rsum);

    let mut v = vec![0; n + 2];
    for (l, r) in lr {
        v[prsum[l] + 1] += 1;
        v[plsum[r] + 1] -= 1;
    }

    for i in 1..=n {
        v[i] += v[i - 1];
    }

    println!("{}", v[1..=n].iter().format("\n"));
}
