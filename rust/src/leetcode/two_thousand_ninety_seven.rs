pub struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        fn dfs(x: i32, g: &mut HashMap<i32, Vec<i32>>, ans: &mut Vec<Vec<i32>>) {
            while let Some(y) = g.get_mut(&x).and_then(Vec::pop) {
                dfs(y, g, ans);
                ans.push(vec![x, y]);
            }
        }

        let mut g: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut in_deg: HashMap<i32, usize> = HashMap::new();
        for p in &pairs {
            let (x, y) = (p[0], p[1]);
            g.entry(x).or_default().push(y);
            *in_deg.entry(y).or_default() += 1;
        }

        let mut start = pairs[0][0];
        for (&x, to) in &g {
            if to.len() == in_deg.get(&x).copied().unwrap_or(0) + 1 {
                start = x;
                break;
            }
        }

        let mut ans = Vec::with_capacity(pairs.len());
        dfs(start, &mut g, &mut ans);
        ans.reverse();
        ans
    }
}