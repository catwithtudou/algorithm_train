pub struct Solution;

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let s = hamsters.as_bytes();
        let mut ans = 0;
        let mut last_food: Option<usize> = None;

        for (i, &ch) in s.iter().enumerate() {
            if ch == b'.' {
                continue;
            }

            if last_food.is_some_and(|pos| pos + 1 == i) {
                continue;
            } else if i + 1 < s.len() && s[i + 1] == b'.' {
                last_food = Some(i + 1);
                ans += 1;
            } else if i > 0 && s[i - 1] == b'.' {
                ans += 1;
            } else {
                return -1;
            }
        }

        ans
    }
}