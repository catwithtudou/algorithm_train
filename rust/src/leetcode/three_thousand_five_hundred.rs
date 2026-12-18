pub struct Solution;

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = k as i64;

        // 计算 cost 的前缀和
        let mut prefix = vec![0i64; n + 1];

        for (i, &x) in cost.iter().enumerate() {
            prefix[i + 1] = prefix[i] + x as i64;
        }

        let mut dp = vec![0i64; n + 1];
        let mut sum_num = 0i64;

        for (i, x) in nums.into_iter().enumerate() {
            let i = i + 1;
            sum_num += x as i64;

            dp[i] = (0..i)
                .map(|j| {
                    dp[j]
                        + sum_num * (prefix[i] - prefix[j])
                        + k * (prefix[n] - prefix[j])
                })
                .min()
                .unwrap();
        }

        dp[n]
    }
}