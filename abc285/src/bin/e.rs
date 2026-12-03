use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        mut a: [i64; n],
    }
    a.insert(0, 0);
    let mut b = vec![0; n + 1];
    for i in 1..=n {
        b[i] = b[i - 1] + a[(i + 1) / 2];
    }

    let mut dp = vec![vec![-1; n + 1]; n + 1];
    dp[1][0] = 0;
    for i in 1..n {
        for j in 0..=n {
            if dp[i][j] < 0 {
                continue;
            }

            dp[i + 1][j + 1] = dp[i + 1][j + 1].max(dp[i][j]);
            dp[i + 1][0] = dp[i + 1][0].max(dp[i][j] + b[j]);
        }
    }

    let mut ans = 0;
    for i in 0..n {
        ans = ans.max(dp[n][i] + b[i]);
    }

    println!("{}", ans);
}
