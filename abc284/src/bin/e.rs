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
        }
        graph[u].push(v);
        graph[v].push(u);
    }

    let mut ans = 1;
    let mut seen = vec![false; n];
    seen[0] = true;
    dfs(0, &graph, &mut seen, &mut ans);

    println!("{}", ans.min(1_000_000));
}

fn dfs(v: usize, graph: &Vec<Vec<usize>>, seen: &mut Vec<bool>, ans: &mut usize) {
    if *ans >= 1_000_000 {
        return;
    }
    let next = &graph[v];
    for &u in next {
        if seen[u] {
            continue;
        }

        seen[u] = true;
        *ans = *ans + 1;
        dfs(u, graph, seen, ans);

        seen[u] = false;
    }
}