use std::collections::HashMap;

use ac_library::Dsu;
use cp_utils::yes_no;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        st: [(String, String); n],
    }
    let mut map = HashMap::new();
    let mut cnt = 0;
    let mut graph = vec![Vec::new(); n * 2];
    for (s, t) in st {
        let s_idx = if let Some(&v) = map.get(&s) {
            v
        } else {
            map.insert(s, cnt);
            cnt += 1;
            cnt - 1
        };

        let t_idx = if let Some(&v) = map.get(&t) {
            v
        } else {
            map.insert(t, cnt);
            cnt += 1;
            cnt - 1
        };

        graph[s_idx].push(t_idx);
    }

    let mut dsu = Dsu::new(n * 2);
    let mut ok = true;
    for v in 0..(n * 2) {
        let next = &graph[v];
        for &u in next {
            if dsu.same(v, u) {
                ok = false;
                break;
            } else {
                dsu.merge(v, u);
            }
        }
    }

    yes_no!(ok);
}
