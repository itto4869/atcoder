use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        s: Chars,
    }
    let mut ans = 0;
    let mut idx = 0;
    while idx < s.len() {
        if s[idx] == '0' {
            if (idx + 1) < s.len() && s[idx + 1] == '0' {
                idx += 2;
            } else {
                idx += 1;
            }
        } else {
            idx += 1;
        }

        ans += 1;
    }

    println!("{}", ans);
}
