use std::collections::HashSet;

use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        mut s: [(i64, i64); n],
        mut t: [(i64, i64); m],
    }
    s.sort_unstable();
    t.sort_unstable();
    let a = (t[0].0 - s[0].0, t[0].1 - s[0].1);
    let b = (t[m - 1].0 - s[n - 1].0, t[m - 1].1 - s[n - 1].1);
    let mut set = HashSet::new();
    for (sr, sc) in s {
        set.insert((sr + a.0, sc + a.1));
        set.insert((sr + b.0, sc + b.1));
    }

    let mut t_set = HashSet::new();
    for ti in t {
        t_set.insert(ti);
    }

    if set == t_set {
        println!("2\n{} {}\n{} {}", a.0, a.1, b.0, b.1);
    } else {
        println!("-1");
    }
}
