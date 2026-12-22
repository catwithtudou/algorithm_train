pub struct Solution;

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let s = s.as_bytes();
        let k = k as usize;
        let mut cnt = vec![0; 26];
        for &c in s {
            cnt[(c - b'a') as usize] += 1;
        }
        cnt.sort_unstable();
        let mut ans = 0;
        for i in 0..26 - k {
            ans += cnt[i];
        }
        ans as _
    }
}