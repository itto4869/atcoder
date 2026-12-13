use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        t: usize,
    }
    for _ in 0..t {
        input! {
            n: usize,
            m: usize,
            mut edges: [(Usize1, Usize1, usize); m],
        }

        edges.sort_unstable_by_key(|e| e.2);

        let mut dp = vec![0usize; n];
        let mut prev = vec![0usize; n];

        for group in edges.chunk_by(|a, b| a.2 == b.2) {
            for &(u, v, _) in group {
                prev[u] = dp[u];
                prev[v] = dp[v];
            }

            for &(u, v, c) in group {
                dp[u] = dp[u].max(prev[v] + c);
                dp[v] = dp[v].max(prev[u] + c);
            }
        }

        println!("{}", dp.into_iter().max().unwrap());
    }
}