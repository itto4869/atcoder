use ac_library::ModInt1000000007;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        k: usize,
    }
    if (k % 9) != 0 {
        println!("0");
        return;
    }

    let mut dp = vec![ModInt1000000007::new(0); k + 1];
    dp[0] = ModInt1000000007::new(1);

    for i in 1..=k {
        dp[i] = dp[i.saturating_sub(9)..i].iter().copied().sum();
    }

    println!("{}", dp[k]);
}
