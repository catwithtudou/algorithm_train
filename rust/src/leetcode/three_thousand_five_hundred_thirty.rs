pub struct Solution;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, mut score: Vec<i32>) -> i32 {
        if edges.is_empty() {
            score.sort_unstable();
            return score
                .iter()
                .enumerate()
                .map(|(i, &s)| s * (i as i32 + 1))
                .sum();
        }

        fn dfs(s: usize, pre: &[usize], score: &[i32], memo: &mut [i32]) -> i32 {
            if memo[s] != -1 {
                return memo[s];
            }

            let step = s.count_ones() as i32 + 1;
            let mut res = 0;
            for (j, &p) in pre.iter().enumerate() {
                if (s & (1 << j)) == 0 && (s | p) == s {
                    res = res.max(dfs(s | (1 << j), pre, score, memo) + score[j] * step);
                }
            }

            memo[s] = res;
            res
        }

        let n = n as usize;
        let mut pre = vec![0usize; n];
        for e in edges {
            pre[e[1] as usize] |= 1 << e[0] as usize;
        }

        let mut memo = vec![-1; 1 << n];
        dfs(0, &pre, &score, &mut memo)
    }
}
