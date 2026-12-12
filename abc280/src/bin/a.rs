use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        h: usize,
        _: usize,
        s: [Chars; h],
    }
    let ans = s.iter().flatten().filter(|&&c| c == '#').count();

    println!("{}", ans);
}
