use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        a: usize,
        b: usize,
    }
    if a * 2 <= b {
        println!("-1");
    } else {        
        let n = 2 * a;
        let m = 2 * a - b;
        let mut ng = 0;
        let mut ok = n.ilog2() as usize + 1;
        while (ok - ng) > 1 {
            let mid = (ng + ok) / 2;
            let p = if mid == 0 {
                0
            } else {
                2usize.pow(mid as u32)
            };

            if n <= m * p {
                ok = mid;
            } else {
                ng = mid;
            }
        }

        println!("{}", ok);
    }
}
