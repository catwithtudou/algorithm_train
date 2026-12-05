pub struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        fn is_consecutive(a: u8, b: u8) -> bool {
            matches!(a.abs_diff(b), 1 | 25)
        }

        let mut st = Vec::with_capacity(s.len());
        for b in s.bytes() {
            if st.last().is_some_and(|&top| is_consecutive(top, b)) {
                st.pop();
            } else {
                st.push(b);
            }
        }

        String::from_utf8(st).unwrap()
    }
}