pub struct Solution;

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n == 1 {
            return 1;
        }
        let mut suf = vec![0; n];
        suf[n-1] = 1;
        let mut ans = 2;
        for i in (1..n-1).rev() {
            if nums[i] <= nums[i+1] {
                suf[i] = suf[i+1] + 1;
                ans = ans.max(suf[i]+1);
            } else {
                suf[i] = 1;
            }
        }
        let mut pre = 1;
        for i in 1..n-1 {
            if nums[i-1] <= nums[i+1] {
                ans = ans.max(pre+suf[i+1]+1);
            }
            if nums[i-1] <= nums[i] {
                pre += 1;
                ans = ans.max(pre+1);
            } else {
                pre = 1;
            }
        }
        ans
    }
}