use num::BigInt;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        t: usize,
    }
    for _ in 0..t {
        input! {
            n: usize,
            a: [BigInt; n]
        }
        let mut v = Vec::new();
        for i in 0..n {
            if i == (n - 2) {
                continue;
            }
            v.push(a[i].clone());
        }

        v.sort_unstable();

        let mut l: BigInt = "0".parse().unwrap();
        let mut r: BigInt = "0".parse().unwrap();
        let mut f = 0;
        for i in 0..(v.len() / 2 - 1) {
            if f == 0 {
                l += &v[i];
                l += &v[v.len() - i - 1];
                f = 1;
            } else {
                r += &v[i];
                r += &v[v.len() - i - 1];
                f = 0;
            }
        }

        if ((&l + &v[v.len() / 2 - 1]) == (&r + &v[v.len() / 2])) || ((&l + &v[v.len() / 2]) == (&r + &v[v.len() / 2 - 1])) {
            print!("YES");
        } else {
            print!("NO");
        }

        let mut v = Vec::new();
        for i in 0..n {
            if i == (n - 1) {
                continue;
            }
            v.push(a[i].clone());
        }

        v.sort_unstable();

        let mut l: BigInt = "0".parse().unwrap();
        let mut r: BigInt = "0".parse().unwrap();
        let mut f = 0;
        for i in 0..(v.len() / 2 - 1) {
            if f == 0 {
                l += &v[i];
                l += &v[v.len() - i - 1];
                f = 1;
            } else {
                r += &v[i];
                r += &v[v.len() - i - 1];
                f = 0;
            }
        }

        if ((&l + &v[v.len() / 2 - 1]) == (&r + &v[v.len() / 2])) || ((&l + &v[v.len() / 2]) == (&r + &v[v.len() / 2 - 1])) {
            println!(" YES");
        } else {
            println!(" NO");
        }
    }
}
