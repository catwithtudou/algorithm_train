pub struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        fn solve(nums: &[i64]) -> i64 {
            let n = nums.len();
            let mut left = vec![0usize; n];
            let mut right = vec![n; n];
            let mut stack: Vec<usize> = Vec::new();

            for (i, &value) in nums.iter().enumerate() {
                while let Some(&j) = stack.last() {
                    if nums[j] > value {
                        break;
                    }

                    right[j] = i;
                    stack.pop();
                }

                left[i] = stack.last().copied().map_or(usize::MAX, |j| j);
                stack.push(i);
            }

            let mut result = 0i64;

            for i in 0..n {
                let left_count = if left[i] == usize::MAX {
                    i + 1
                } else {
                    i - left[i]
                };

                let right_count = right[i] - i;

                result += left_count as i64
                    * right_count as i64
                    * nums[i];
            }

            result
        }

        let mut nums: Vec<i64> = nums.into_iter().map(i64::from).collect();

        let maximum_contribution = solve(&nums);

        for value in &mut nums {
            *value = -*value;
        }

        maximum_contribution + solve(&nums)
    }
}