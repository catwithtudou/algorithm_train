pub struct Solution;

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut mx = 0;
        let mut mx2 = 0;
        for v in nums {
            let v = v.abs();
            if v > mx {
                mx2 = mx;
                mx = v;
            } else if v > mx2 {
                mx2 = v;
            }
        }
        mx as i64 * mx2 as i64 * 1e5 as i64
    }
}