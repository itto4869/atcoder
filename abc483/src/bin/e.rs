use std::collections::HashMap;
use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        s: [Chars; n],
    }
    let mut map = HashMap::new();
    for i in 0..n {
        *map.entry(s[i].iter().collect::<String>()).or_insert(0usize) += 1;
    }

    let mut a = 0;
    for (_, v) in map {
        a += (v * (v - 1)) / 2;
    }

    let mut b = 0;
    for k in 0..m {
        let mut map = HashMap::new();
        for i in 0..n {
            let mut x = String::new();
            for j in 0..m {
                if j == k {
                    continue;
                }

                x.push(s[i][j]);
            }

            *map.entry(x).or_insert(0usize) += 1;
        }

        for (_, v) in map {
            b += (v * (v - 1)) / 2;
        }
    }

    let mut c = 0;
    for k1 in 0..m {
        for k2 in (k1 + 1)..m {
            let mut map = HashMap::new();
            for i in 0..n {
                let mut x = String::new();
                for j in 0..m {
                    if k1 == j || k2 == j {
                        continue;
                    }

                    x.push(s[i][j]);
                }
                
                *map.entry(x).or_insert(0usize) += 1;
            }

            for (_, v) in map {
                c += (v * (v - 1)) / 2;
            }
        }
    }

    let ans = (((m - 1) * (m - 2)) / 2) * a  + c - (m - 2) * b;
    println!("{}", ans);
}
