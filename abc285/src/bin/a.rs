use cp_utils::yes_no;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        a: usize,
        b: usize,
    }
    yes_no!(b == (a * 2) || b == (a * 2 + 1));
}
