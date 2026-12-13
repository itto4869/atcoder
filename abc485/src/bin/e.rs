use std::collections::VecDeque;

use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
    }
    let mut graph = vec![Vec::new(); n];
    for _ in 0..m {
        input! {
            u: Usize1,
            v: Usize1,
            c: usize,
        }
        graph[u].push((v, c));
    }

    let mut seen = vec![vec![]; n];
    let mut queue = VecDeque::from([(0, None, 0usize)]);

    while let Some((v, prev, d)) = queue.pop_front() {
        if v == (n - 1) {
            println!("{d}");
            return;
        }

        for &(u, c) in &graph[v] {
            if u == 0 || prev == Some(c) {
                continue;
            }

            if seen[u].len() == 2 || seen[u].contains(&c) {
                continue;
            }

            seen[u].push(c);
            queue.push_back((u, Some(c), d + 1));
        }
    }

    println!("-1");
}