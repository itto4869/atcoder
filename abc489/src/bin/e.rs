use ac_library::FenwickTree;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        sl: [(Usize1, usize); n],
    }
    let mut v = Vec::new();
    for &(s, l) in &sl {
        v.push((s, 0, s + l));
        v.push((s + l, 1, s + m));
    }

    v.sort_unstable();

    let mut bit = FenwickTree::new(3 * m, 0usize);
    let mut ans = 0;
    for (_, t, u) in v {
        if t == 0 {
            bit.add(u, 1);
        } else {
            ans += bit.sum(u..3 * m);
        }
    }

    println!("{}", ans);
}
