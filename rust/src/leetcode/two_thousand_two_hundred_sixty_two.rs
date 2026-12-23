pub struct Solution;

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last = [-1i64; 26];
        let mut f = 0i64;
        let mut ans = 0i64;

        for (i, ch) in s.bytes().enumerate() {
            let idx = (ch - b'a') as usize;
            let i = i as i64;

            f += i - last[idx];
            ans += f;
            last[idx] = i;
        }

        ans
    }
}