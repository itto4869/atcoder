use std::collections::VecDeque;
use proconio::{fastout, input, marker::Usize1};

fn comb2(n: usize) -> usize {
    n * n.saturating_sub(1) / 2
}

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        edges: [(Usize1, Usize1); m],
    }

    let mut graph = vec![Vec::new(); n];

    for (u, v) in edges {
        graph[u].push(v);
        graph[v].push(u);
    }

    let mut color = vec![-1; n];
    let mut ans = comb2(n) - m;

    for s in 0..n {
        if color[s] != -1 {
            continue;
        }

        let mut queue = VecDeque::new();
        let mut cnt = [1, 0];

        color[s] = 0;
        queue.push_back(s);

        while let Some(v) = queue.pop_front() {
            for &u in &graph[v] {
                if color[u] == color[v] {
                    println!("0");
                    return;
                }

                if color[u] != -1 {
                    continue;
                }

                color[u] = 1 - color[v];
                cnt[color[u] as usize] += 1;
                queue.push_back(u);
            }
        }

        ans -= comb2(cnt[0]) + comb2(cnt[1]);
    }

    println!("{}", ans);
}