use std::collections::{HashMap, VecDeque};

use cp_graph::FunctionalGraph;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        mut p: [Usize1; n],
    }
    let mut steps = 1;
    while steps < n {
        p = p.iter().map(|&v| p[v]).collect();
        steps *= 2;
    }

    let mut count = vec![0usize; n];
    let mut ans = 0;
    for v in p {
        ans += count[v];
        count[v] += 1;
    }

    println!("{ans}");
}