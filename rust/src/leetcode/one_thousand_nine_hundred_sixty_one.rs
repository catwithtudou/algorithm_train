pub struct Solution;

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut sum = 0;
        let n = s.len();
        for word in words {
            sum += word.len();
            if sum > n || word != s[sum - word.len()..sum].to_string() {
                return false;
            }
            if sum == n {
                return true;
            }
        }
        false
    }
}