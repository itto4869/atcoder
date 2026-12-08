use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        n: usize,
        s: Chars,
    }
    let mut ans = String::new();
    let mut ok = false;
    for c in s {
        if c == '"' {
            ok = !ok;
        }

        if ok {
            ans.push(c);
        } else if c == ',' {
            ans.push('.');
        } else {
            ans.push(c);
        }
    }

    println!("{}", ans);
}
