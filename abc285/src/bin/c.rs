use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        s: Chars,
    }
    let mut ans = 1;
    for i in 1..s.len() {
        ans += 26usize.pow(i as u32);
    }

    for (i, &c) in s.iter().enumerate() {
        ans += ((c as u8 - b'A') as usize) * 26usize.pow((s.len() - i - 1) as u32);
    }

    println!("{}", ans);
}
