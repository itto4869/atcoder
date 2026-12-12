use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        k: usize,
        d: usize,
        a: [usize; n],
    }
    let mut dp = vec![vec![vec![-1; d]; k + 1]; n + 1];
    for i in 0..=n {
        dp[i][0][0] = 0;
    }
    for i in 1..=n {
        let ai = a[i - 1];
        let r = ai % d;
        for j in 1..=k.min(i) {
            for l in 0..d {
                if l < r {
                    let prev = dp[i - 1][j - 1][d - (r - l)];
                    if prev == -1 {
                        dp[i][j][l] = dp[i - 1][j][l];
                        continue;
                    }
                    dp[i][j][l] = dp[i - 1][j][l].max(prev + ai as i64);
                } else {
                    let prev = dp[i - 1][j - 1][(l - r) % d];
                    if prev == -1 {
                        dp[i][j][l] = dp[i - 1][j][l];
                        continue;
                    }
                    dp[i][j][l] = dp[i - 1][j][l].max(prev + ai as i64);
            }
            }
        }
    }

    let ans = dp[n][k][0];
    println!("{}", ans);
}
