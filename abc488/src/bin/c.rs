use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        n: usize,
        s: Chars,
    }
    let mut v = vec![0; n + 1];
    for i in 0..n {
        if s[i] == '1' {
            v[i + 1] = v[i] + 1;
        } else {
            v[i + 1] = v[i];
        }
    }

    let cnt = s.iter().filter(|&&c| c == '1').count();
    let mut ans = usize::MAX;
    for l in 0..(n - cnt + 1) {
        ans = ans.min(cnt - (v[l + cnt] - v[l]));
    }

    println!("{}", ans);
}
