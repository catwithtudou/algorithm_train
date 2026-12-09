pub struct Solution;

impl Solution {
    pub fn match_replacement(
        s: String,
        sub: String,
        mappings: Vec<Vec<char>>,
    ) -> bool {
        let mut can_replace = [[false; 128]; 128];

        for p in mappings {
            can_replace[p[0] as usize][p[1] as usize] = true;
        }

        let s = s.as_bytes();
        let sub = sub.as_bytes();

        s.windows(sub.len()).any(|window| {
            sub.iter().zip(window).all(|(&a, &b)| {
                a == b || can_replace[a as usize][b as usize]
            })
        })
    }
}