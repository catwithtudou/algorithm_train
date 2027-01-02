pub struct Solution;

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut mx = '/';
        let mut mx2 = '/';
        for ch in s.chars() {
            if !ch.is_ascii_digit() {
                continue;
            }
            if ch > mx {
                mx2 = mx;
                mx = ch;
            } else if ch < mx && ch > mx2 {
                mx2 = ch;
            }
        }
        if mx2 == '/' {
            -1
        } else {
            mx2.to_digit(10).unwrap() as i32
        }
    }
}