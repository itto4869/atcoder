use ac_library::Dsu;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        n: usize,
        m: usize,
    }
    let mut dsu = Dsu::new(n);
    for _ in 0..m {
        input! {
            u: Usize1,
            v: Usize1,
        }
        dsu.merge(u, v);
    }

    println!("{}", dsu.groups().len());
}
