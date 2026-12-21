pub struct Solution;

use std::cmp::Ordering;

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        const BIAS: i32 = 999;
        const MX: usize = (BIAS * 2 + 1) as usize;

        fn dfs(
            i: usize,
            j: usize,
            d: i32,
            s1: &[u8],
            s2: &[u8],
            vis: &mut [Vec<[bool; MX]>],
        ) -> bool {
            let (n, m) = (s1.len(), s2.len());
            if i == n && j == m {
                return d == 0;
            }

            let idx = (d + BIAS) as usize;
            if vis[i][j][idx] {
                return false;
            }
            vis[i][j][idx] = true;

            if i < n && s1[i].is_ascii_digit() {
                let mut x = 0;
                for (k, &b) in s1
                    .iter()
                    .enumerate()
                    .skip(i)
                    .take_while(|(_, b)| b.is_ascii_digit())
                {
                    x = x * 10 + i32::from(b - b'0');
                    if dfs(k + 1, j, d + x, s1, s2, vis) {
                        return true;
                    }
                }
                return false;
            }

            if j < m && s2[j].is_ascii_digit() {
                let mut x = 0;
                for (k, &b) in s2
                    .iter()
                    .enumerate()
                    .skip(j)
                    .take_while(|(_, b)| b.is_ascii_digit())
                {
                    x = x * 10 + i32::from(b - b'0');
                    if dfs(i, k + 1, d - x, s1, s2, vis) {
                        return true;
                    }
                }
                return false;
            }

            match d.cmp(&0) {
                Ordering::Less => i < n && dfs(i + 1, j, d + 1, s1, s2, vis),
                Ordering::Greater => j < m && dfs(i, j + 1, d - 1, s1, s2, vis),
                Ordering::Equal => {
                    i < n && j < m && s1[i] == s2[j] && dfs(i + 1, j + 1, 0, s1, s2, vis)
                }
            }
        }

        let (s1, s2) = (s1.as_bytes(), s2.as_bytes());
        let mut vis = vec![vec![[false; MX]; s2.len() + 1]; s1.len() + 1];
        dfs(0, 0, 0, s1, s2, &mut vis)
    }
}
