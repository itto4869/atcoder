use cp_data_structure::prefix_sum::prefix_sum;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        mut a: [i64; n],
        q: usize,
    }
    a.sort_unstable();
    let psum = prefix_sum(&a);
    let mut d = 0i64;
    let mut l = 0;
    let mut d2 = 0i64;
    for _ in 0..q {
        input! {
            x: i64,
        }
        d += x;
        d2 += x;
        d2 = d2.max(0);

        let mut res = 0;
        if x >= 0 {
            res += psum[n] - psum[l] + d * (n - l) as i64;
            res += l as i64 * d2.max(0);
        } else if d < 0 {
            let idx = a.partition_point(|&p| p < -d);
            l = l.max(idx);
            
            res += psum[n] - psum[l] + d * (n - l) as i64;
            res += l as i64 * d2.max(0);
        } else {
            res += psum[n] - psum[l] + d * (n - l) as i64;
            res += l as i64 * d2.max(0);
        }

        println!("{}", res);
    }
}
