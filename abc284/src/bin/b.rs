use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        t: usize,
    }
    for _ in 0..t {
        input! {
            n :usize,
        }
        let mut res = 0;
        for _ in 0..n {
            input! {
                a: usize,
            }

            if a % 2 == 1 {
                res += 1;
            }
        }

        println!("{}", res);
    }
}
