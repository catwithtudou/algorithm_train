pub struct Solution;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        fn dfs(x: usize, g: &[Vec<usize>], vis: &mut [bool], idx: &mut Vec<usize>) {
            vis[x] = true;
            idx.push(x);
            for &y in &g[x] {
                if !vis[y] {
                    dfs(y, g, vis, idx);
                }
            }
        }

        let s = s.as_bytes();
        let n = s.len();
        let mut g = vec![vec![]; n];
        for p in pairs {
            let (x, y) = (p[0] as usize, p[1] as usize);
            g[x].push(y);
            g[y].push(x);
        }

        let mut vis = vec![false; n];
        let mut idx = Vec::new();
        let mut t = Vec::new();
        let mut ans = vec![0u8; n];

        for start in 0..n {
            if vis[start] {
                continue;
            }

            idx.clear();
            dfs(start, &g, &mut vis, &mut idx);
            idx.sort_unstable();

            t.clear();
            t.extend(idx.iter().map(|&j| s[j]));
            t.sort_unstable();

            for (&i, &ch) in idx.iter().zip(&t) {
                ans[i] = ch;
            }
        }

        String::from_utf8(ans).unwrap()
    }
}