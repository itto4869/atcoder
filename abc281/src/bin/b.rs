use cp_utils::yes_no;
use proconio::{fastout, input, marker::Bytes};

#[fastout]
fn main() {
    input! {
        s: Bytes,
    }
    if s.len() != 8 {
        println!("No");
        return;
    }

    let mut ok = true;
    if !((s[0] - b'A') >= 0 && (s[0] - b'A') <= 25) {
        ok = false;
    }

    if !((s[7] - b'A') >= 0 && (s[7] - b'A') <= 25) {
        ok = false;
    }

    if !((s[1] - b'0') >= 1 && (s[1] - b'0') <= 9) {
        ok = false;
    }

    for i in 1..=6 {
        if !((s[i] - b'0') >= 0 && (s[i] - b'0') <= 9) {
            ok = false;
        }
    }

    yes_no!(ok);
}
