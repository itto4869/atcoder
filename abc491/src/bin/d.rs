use cp_data_structure::segment_tree_beats::SegmentTreeBeats;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        a: [i64; n],
        q: usize,
    }
    let mut beats = SegmentTreeBeats::new(&a);
    for _ in 0..q {
        input! {
            x: i64,
        }
        beats.add(0, n, x);
        beats.chmax(0, n, 0);
        let res = beats.sum(0, n);

        println!("{}", res);
    }
}
