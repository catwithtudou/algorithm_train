pub struct Solution;

impl Solution {
    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        fn solve(grid: &[Vec<i32>]) -> i32 {
            let n = grid[0].len();
            let mut prev = vec![0; n + 2];
            let mut curr = vec![0; n + 2];
            let mut ans = 0;

            for row in grid.iter().rev() {
                for (j, &x) in row.iter().enumerate() {
                    curr[j + 1] = if x > 0 {
                        prev[j].min(prev[j + 1]).min(prev[j + 2]) + 1
                    } else {
                        0
                    };

                    ans += (curr[j + 1] - 1).max(0);
                }

                std::mem::swap(&mut prev, &mut curr);
            }

            ans
        }

        let ans = solve(&grid);
        grid.reverse();

        ans + solve(&grid)
    }
}