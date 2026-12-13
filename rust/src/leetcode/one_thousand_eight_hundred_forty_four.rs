pub struct Solution;

impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut s = s.into_bytes();
        for i in (1..s.len()).step_by(2) {
            s[i] += s[i - 1] - b'0';
        }
        unsafe { String::from_utf8_unchecked(s) }
    }
}