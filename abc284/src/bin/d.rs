use cp_math::prime_factorization::prime_factorize;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        t: usize,
    }
    for _ in 0..t {
        input! {
            n: u64,
        }
        let v = prime_factorize(n);
        if v[0].1 == 2 {
            println!("{} {}", v[0].0, v[1].0);
        } else {
            println!("{} {}", v[1].0, v[0].0);
        }
    }
}
