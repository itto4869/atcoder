use cp_utils::yes_no;
use proconio::{fastout, input, marker::Bytes};

#[fastout]
fn main() {
    input! {
        s: Bytes
    }
    let mut v = vec![false; 26];
    let mut stack = Vec::new();
    let mut ok = true;
    for i in 0..s.len() {
        let c = s[i];
        if c == b'(' {
            stack.push(c);
        } else if c == b')' {
            while let Some(t) = stack.pop() {
                if t == b'(' {
                    break;
                } else {
                    v[(t - b'a') as usize] = false;
                }
            }
        } else {
            if v[(c - b'a') as usize] {
                ok = false;
            } else {
                stack.push(c);
                v[(c - b'a') as usize] = true;
            }
        }
    }

    yes_no!(ok);
}
