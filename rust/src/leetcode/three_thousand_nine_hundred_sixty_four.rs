pub struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0; n + 1];
        for (i, &v) in lights.iter().enumerate() {
            if v > 0 {
                diff[0.max(i as i32 - v) as usize] += 1;
                diff[n.min(i + v as usize + 1) as usize] -= 1;
            }
        }
        let mut sum_d = 0;
        let mut ans = 0;
        for i in 0..n {
            sum_d += diff[i];
            if sum_d == 0 {
                ans += 1;
                sum_d += 1;
                diff[n.min(i + 3) as usize] -= 1;
            }
        }
        ans
    }
}
