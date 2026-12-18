pub struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();

        if n <= 3 {
            return n as i32;
        }

        // 计算相邻元素的差值
        let diff = |i: usize| nums[i] as i64 - nums[i - 1] as i64;

        // pre[i]：以 i 结尾的最长等差子数组长度
        let mut pre = vec![2; n];
        pre[0] = 1;

        for i in 2..n {
            if diff(i) == diff(i - 1) {
                pre[i] = pre[i - 1] + 1;
            }
        }

        let mut ans = *pre.iter().max().unwrap() + 1;

        if ans >= n as i32 {
            return n as i32;
        }

        // suf[i]：以 i 开始的最长等差子数组长度
        let mut suf = vec![2; n];
        suf[n - 1] = 1;

        for i in (0..n - 2).rev() {
            if diff(i + 1) == diff(i + 2) {
                suf[i] = suf[i + 1] + 1;
            }
        }

        // 枚举修改 nums[i]，尝试连接左右等差子数组
        for i in 1..n - 1 {
            let d2 = nums[i + 1] as i64 - nums[i - 1] as i64;

            if d2 % 2 != 0 {
                continue;
            }

            let d = d2 / 2;
            let left = i > 1 && diff(i - 1) == d;
            let right = i + 2 < n && diff(i + 2) == d;

            let len = match (left, right) {
                (true, true) => pre[i - 1] + 1 + suf[i + 1],
                (true, false) => pre[i - 1] + 2,
                (false, true) => suf[i + 1] + 2,
                (false, false) => 3,
            };

            ans = ans.max(len);
        }

        ans
    }
}