use cp_math::prime_factorization::prime_factorize;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        mut k: usize,
    }
    let mut ans = 0;

    for (p, e) in prime_factorize(k) {
        let (mut m, mut count) = (0, 0);

        while count < e {
            m += p;
            let mut x = m;
            while (x % p) == 0 {
                count += 1;
                x /= p;
            }
        }

        ans = ans.max(m);
    }

    println!("{}", ans);
}
