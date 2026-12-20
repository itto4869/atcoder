use cp_graph::FunctionalGraph;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        a: [Usize1; n],
    }
    let graph = FunctionalGraph::new(a.clone());
    let mut ans = 0;
    for cycle in graph.cycles() {
        ans += cycle.len();
    }

    println!("{}", ans);
}
