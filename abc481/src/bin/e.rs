use cp_algorithm::polar_angle_sort;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        t: usize,
    }
    for _ in 0..t {
        input! {
            n: usize,
            xy: [(i64, i64); n],
        }
        let v = polar_angle_sort(&xy);
        let v = v.repeat(2);
        let mut l = 0;
        let mut r = 0;
        let mut ans = 0;
        while l < n && r < (l + n) {
            let (xl, yl) = v[l];
            let (xr, yr) = v[r];

            if (xl * yr - xr * yl) < 0 {
                l += 1;
            } else {
                ans = ans.max(r - l + 1);
                r += 1;
            }
        }

        println!("{}", ans);
    }
}
