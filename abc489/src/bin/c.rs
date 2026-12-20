use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        q: usize,
        lr: [(usize, usize); n],
    }
    let mut lv = Vec::new();
    let mut rv = Vec::new();
    for &(l, r) in &lr {
        lv.push(l);
        rv.push(r);
    }

    lv.sort_unstable();
    rv.sort_unstable();

    for _ in 0..q {
        input! {
            s: usize,
            t: usize,
        }
        let s_cnt = rv.partition_point(|&x| x <= s);
        let t_cnt = n - lv.partition_point(|&x| x < t);

        println!("{}", s_cnt + t_cnt);
    }
}
