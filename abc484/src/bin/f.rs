use ac_library::{Max, Min, Segtree};
use cp_utils::yes_no;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        q: usize,
        a: [i64; n],
    }
    let mut segmax = Segtree::<Max<i64>>::new(n);
    let mut segmin = Segtree::<Min<i64>>::new(n);

    for i in 0..n {
        segmax.set(i, a[i]);

        if a[i] == -1 {
            segmin.set(i, i64::MAX);
        } else {
            segmin.set(i, a[i]);
        }
    }

    for _ in 0..q {
        input! {
            t: usize,
        }
        if t == 1 {
            input! {
                i: Usize1,
                x: i64,
            }

            segmax.set(i, x);
            if x == -1 {
                segmin.set(i, i64::MAX);
            } else {
                segmin.set(i, x);
            }
        } else {
            input! {
                l: Usize1,
                r: usize,
            }

            let ok = segmax.prod(l..r) <= segmin.prod(l..r);
            yes_no!(ok);
        }
    }
}
