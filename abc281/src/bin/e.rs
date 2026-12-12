use std::{cmp::Reverse, collections::BTreeMap};

use itertools::Itertools;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
        k: usize,
        a: [usize; n],
    }
    let mut btree = BTreeMap::new();
    for i in 0..m {
        *btree.entry(a[i]).or_insert(0) += 1;
    }

    let mut cnt = 0;
    let mut res = 0;
    let mut max_key = 0;
    let mut max_key_cnt = 0;
    for (&key, &value) in &btree {
        for _ in 0..value.min(k - cnt) {
            res += key;
        }

        max_key = max_key.max(key);
        max_key_cnt = value.min(k - cnt);
        cnt += value;
        if cnt >= k {
            break;
        }
    }

    let mut ans = Vec::new();
    ans.push(res);
    for i in m..n {
        let t = a[i - m];
        let value = *btree.get(&t).unwrap();
        let mut f = false;
        if t <= max_key {
            res -= t;
            f = true;
        }

        if value == 1 {
            if max_key == t {
                let (&key, &value) = btree.range(0..(max_key - 1)).next_back().unwrap();
                let max_key = key;
                let max_key_cnt = value;
            }
            btree.remove(&t);
        } else {
            btree.insert(t, value - 1);
        }

        let ai = a[i];
        *btree.entry(ai).or_insert(0) += 1;

        if f {
            if ai <= max_key {
                res += ai;
            } else {
                if btree.contains_key(&max_key) {
                    if max_key_cnt < *btree.get(&max_key).unwrap() {
                        res += max_key;
                        max_key_cnt += 1;
                    } else {
                        let (&key, &value) = btree.range((max_key + 1)..).next().unwrap();
                        max_key = key;
                        max_key_cnt = 1;
                        res += max_key;
                    }
                } else {
                    let (&key, &value) = btree.range((max_key + 1)..).next().unwrap();
                    max_key = key;
                    max_key_cnt = 1;
                    res += max_key;
                }
            }
        }

        ans.push(res);
    }

    println!("{}", ans.iter().format(" "));
}
