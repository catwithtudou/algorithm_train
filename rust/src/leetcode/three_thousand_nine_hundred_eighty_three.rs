pub struct Solution;

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let n = s.len();

        if n > t.len() {
            return false;
        }

        if n == 0 {
            return true;
        }

        let (mut j0, mut j1) = (0, 0);

        for ch in t.bytes() {
            // 已经修改过一次，正常匹配
            if s[j1] == ch {
                j1 += 1;
            }

            // 使用一次修改机会，强制匹配
            j1 = j1.max(j0 + 1);

            // 不使用修改机会，正常匹配
            if s[j0] == ch {
                j0 += 1;
            }

            if j1 == n {
                return true;
            }
        }

        false
    }
}