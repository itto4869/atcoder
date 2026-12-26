use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        a: [usize; n],
        b: [usize; n],
    }
    let mut ans = 0;
    for i in 0..n {
        let mut cnt = 0;
        for j in 0..n {
            if a[(i + j) % n] == b[j] {
                cnt += 1;
            }
        }

        ans = ans.max(cnt);
    }

    println!("{}", ans);
}
