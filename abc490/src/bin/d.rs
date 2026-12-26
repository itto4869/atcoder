use std::{cmp::Reverse, collections::BinaryHeap};

use itertools::Itertools;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        y: usize,
        p: [usize; 8],
    }
    let mut graph = vec![Vec::new(); n];
    for _ in 0..m {
        input! {
            u: Usize1,
            v: Usize1,
            c: Usize1,
        }
        graph[u].push((v, c));
        graph[v].push((u, c));
    }

    let mut ans = i64::MAX;
    for i in 1..=8 {
        for comb in (0..8).combinations(i) {
            let mut sum = 0;
            for &idx in &comb {
                sum += p[idx];
            }
            if sum > y {
                continue;
            }

            let mut pq = BinaryHeap::new();
            let mut dist = vec![-1; n];
            dist[0] = 0;
            pq.push(Reverse((0, 0)));

            while let Some(Reverse((d, v))) = pq.pop() {
                let next = &graph[v];
                for &(u, c) in next {
                    if !comb.contains(&&c) {
                        continue;
                    }

                    if dist[u] != -1 {
                        continue;
                    }

                    dist[u] = d + 1;
                    pq.push(Reverse((d + 1, u)));
                }
            }

            if dist[n - 1] != -1 {
                ans = ans.min(dist[n - 1]);
            }
        }
    }

    if ans == i64::MAX {
        println!("-1");
    } else {
        println!("{}", ans);
    }
}
