use std::collections::HashMap;

use ac_library::{Additive, Segtree};
use cp_data_structure::prefix_sum::prefix_sum;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        l: i64,
        r: i64,
        a: [i64; n],
    }
    let psum = prefix_sum(&a);
    let mut v = psum.clone();
    v.sort_unstable();
    v.dedup();

    let map: HashMap<_, _> = v.iter()
        .enumerate()
        .map(|(i, &x)| (x, i))
        .collect();

    let mut count = vec![0; v.len()];
    for &x in psum.iter().skip(1) {
        count[map[&x]] += 1;
    }

    let mut segtree = Segtree::<Additive<usize>>::from_iter(count);

    let mut ans = 0;
    for i in 0..n {
        let left = v.partition_point(|&x| x < psum[i] + l);
        let right = v.partition_point(|&x| x <= psum[i] + r);

        ans += segtree.prod(left..right);

        let j = map[&psum[i + 1]];
        segtree.set(j, segtree.get(j) - 1);
    }

    println!("{ans}");
}
