use ac_library::ModInt998244353 as Mint;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        p: usize,
    }
    let q = Mint::new(p) / 100;
    let mut diff = Mint::new(0);
    let mut ans = Mint::new(0);
    
    for _ in 0..n {
        diff = Mint::new(1) - q * diff;
        ans += diff;
    }
    
    println!("{}", ans);
}