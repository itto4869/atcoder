use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        a: [usize; n],
    }
    let mut ans = -1;
    let mut max_v = 0;
    for i in (0..n).rev() {
        let ai = a[i];
        let mut cnt = 0;
        for j in 0..n {
            if a[j] == ai {
                cnt += 1;
            }
        }

        if cnt == 1 && ai > max_v {
            max_v = ai;
            ans = i as i64 + 1;
        }
    }

    println!("{}", ans);
}
