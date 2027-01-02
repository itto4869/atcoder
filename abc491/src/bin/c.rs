use std::collections::HashSet;

use cp_math::base_conversion::convert_base;
use itertools::Itertools;
use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        s: Chars,
        b: usize,
    }
    let mut set: HashSet<usize> = HashSet::new();
    for perm in s.iter().permutations(s.len()) {
        let mut si = String::new();
        if *perm[0] == '0' {
            continue;
        }
        for &c in perm {
            si.push(c);
        }

        let num = si.parse();
        match num {
            Ok(v) => set.insert(v),
            Err(v) => continue,
        };
        
    }

    let mut ans = Vec::new();
    for perm in s.iter().permutations(s.len()) {
        if *perm[0] == '0' {
            continue;
        }
        let mut si = String::new();
        for &c in perm {
            si.push(c);
        }

        let bnum: Result<usize, _> = si.parse();
        match bnum {
            Ok(v) => {
                let cbnum = convert_base(v, 10, b).unwrap();
                let num: usize = cbnum.parse().unwrap();
                if set.contains(&num) {
                    let res = convert_base(num, b, 10).unwrap();
                    ans.push(res);
                }
            },
            Err(v) => continue
        };
    }

    ans.sort_unstable();
    if !ans.is_empty() {
        println!("{}", ans.iter().unique().format("\n"));
    }
}
