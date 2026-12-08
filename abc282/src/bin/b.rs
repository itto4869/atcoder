use itertools::Itertools;
use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        s: [Chars; n],
    }
    let mut ans = 0;
    for comb in (0..n).combinations(2) {
        let mut v = vec![false; m];
        for i in comb {
            for j in 0..m {
                if s[i][j] == 'o' {
                    v[j] = true;
                }
            }
        }

        if v.iter().all(|&p| p) {
            ans += 1;
        }
    }

    println!("{}", ans);
}
