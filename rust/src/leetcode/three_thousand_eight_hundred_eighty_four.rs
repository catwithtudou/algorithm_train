pub struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let n = s.len();
        let s = s.as_bytes();
        for i in 0..=(n / 2) {
            if s[i] == s[n - i - 1] {
                return i as _;
            }
        }

        -1
    }
}
