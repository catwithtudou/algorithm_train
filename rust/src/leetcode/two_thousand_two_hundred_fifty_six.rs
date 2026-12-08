pub struct Solution;

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let total: i64 = nums.iter().map(|&x| i64::from(x)).sum();

        let mut s: i64 = 0;
        let mut min_diff = i64::MAX;
        let mut ans = 0;

        for (i, &x) in nums[..n - 1].iter().enumerate() {
            s += i64::from(x);
            let left_avg = s / (i + 1) as i64;
            let right_avg = (total - s) / (n - 1 - i) as i64;
            let diff = (left_avg - right_avg).abs();
            if diff < min_diff {
                min_diff = diff;
                ans = i;
            }
        }

        // 特殊处理 i = n - 1 的情况
        if (total / n as i64) < min_diff {
            ans = n - 1;
        }

        ans as i32
    }
}