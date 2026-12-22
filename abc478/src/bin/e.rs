use ac_library::SccGraph;
use itertools::Itertools;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        q: usize,
    }
    let mut scc_graph = SccGraph::new(n);
    let mut lt = Vec::new();
    for _ in 0..q {
        input! {
            t: usize,
            u: Usize1,
            v: Usize1,
        }
        scc_graph.add_edge(u, v);
        if t == 1 {
            lt.push((u, v));
        }
    }

    let mut ans = vec![0; n];
    for (i, c) in scc_graph.scc().iter().enumerate() {
        for &u in c {
            ans[u] = i + 1;
        }
    }

    for (u, v) in lt {
        if ans[u] == ans[v] {
            println!("No");
            return;
        }
    }

    println!("Yes\n{}", ans.iter().format(" "));
}
