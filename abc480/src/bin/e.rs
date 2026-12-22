use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
    }
    let mut ans = 0;
    for a in 1..=1_000_000 {
        let mut k = 3;
        let mut nn = n / a / (a + 1) / (a + 2);
        while nn > 0 {
            let mut ok = 0;
            let mut ng = 1_000_000_000;
            while (ng - ok) > 1 {
                let mid = (ok + ng) / 2;
                let mut s = n;
                for i in 0..k {
                    s /= a + i * mid;
                }

                if s > 0 {
                    ok = mid;
                } else {
                    ng = mid;
                }
            }

            ans += ok;
            nn /= a + k;
            k += 1;
        }
    }

    println!("{}", ans);
}
