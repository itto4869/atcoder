use cp_utils::yes_no;
use proconio::{fastout, input, marker::Chars};

#[fastout]
fn main() {
    input! {
        s: Chars,
        t: Chars,
        u: Chars,
    }
    yes_no!(s.contains(&u[0]) && t.contains(&u[1]));
}
