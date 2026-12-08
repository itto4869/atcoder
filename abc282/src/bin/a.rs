use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        k: usize,
    }
    let mut ans = String::new();
    for i in 0..k {
        ans.push((b'A' + i as u8) as char);
    }

    println!("{}", ans);
}
