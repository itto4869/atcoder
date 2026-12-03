use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        n: usize,
        s: Chars,
    }
    for i in 1..n {
        let mut l = 0;
        let mut res = 0;
        while l + i < n {
            if s[l] != s[l + i] {
                res = res.max(l + 1);
            } else {
                break;
            }

            l += 1;
        }

        println!("{}", res);
    }
}
