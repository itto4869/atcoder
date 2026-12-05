use std::collections::VecDeque;

use cp_grid::neighbors4;
use proconio::{fastout, input};

#[fastout]
fn main() {
    input! {
        n: usize,
        grid: [[usize; n]; n],
    }
    let mut queue = VecDeque::new();
    queue.push_back((0, 0, 1));
    let mut dist = vec![vec![(-1, -1); n]; n];
    dist[0][0].1 = 1;
    while let Some((r, c, m)) = queue.pop_front() {
        let next = neighbors4(r, c, n, n);
        for (nr, nc) in next {

            if (m + 1) % 2 == 0 {
                if dist[nr][nc].0 != -1  {
                    continue;
                }

                if grid[nr][nc] >= grid[r][c] {
                    continue;
                }

                dist[nr][nc].0 = m + 1;
                queue.push_back((nr, nc, m + 1));
            } else {
                if dist[nr][nc].1 != -1 {
                    continue;
                }

                if grid[nr][nc] <= grid[r][c] {
                    continue;
                }

                dist[nr][nc].1 = m + 1;
                queue.push_back((nr, nc, m + 1));
            }
        }
    }

    if dist[n - 1][n - 1].0 == -1 || dist[n - 1][n - 1].1 == -1 {
        println!("{}", dist[n - 1][n - 1].0.max(dist[n - 1][n - 1].1));
    } else {
        println!("{}", dist[n - 1][n - 1].0.min(dist[n - 1][n - 1].1));
    }
}
