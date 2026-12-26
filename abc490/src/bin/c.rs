use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        w: usize,
        grid: [Chars; 2],
    }

    let mut dp = [0usize; 3];

    for j in 0..w {
        let mut next = [0usize; 3];

        // 何も置かない
        next[0] = dp[0].max(dp[1]).max(dp[2]);

        // 上段に置く
        if grid[0][j] == '.' {
            next[1] = dp[0].max(dp[2]) + 1;
        }

        // 下段に置く
        if grid[1][j] == '.' {
            next[2] = dp[0].max(dp[1]) + 1;
        }

        dp = next;
    }

    println!("{}", dp[0].max(dp[1]).max(dp[2]));
}