pub struct Solution;

use std::collections::HashSet;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let mask = (1 << n.min(6)) - 1;
        let flips = [
            0b111111 & mask,
            0b101010 & mask,
            0b010101 & mask,
            0b001001 & mask,
        ];

        let mut states = HashSet::new();

        for i in 0..(1u32 << flips.len()) {
            let k = i.count_ones() as i32;

            if k > presses || (presses - k) % 2 != 0 {
                continue;
            }

            let mut state = 0;

            for (j, &flip) in flips.iter().enumerate() {
                if (i >> j) & 1 != 0 {
                    state ^= flip;
                }
            }

            states.insert(state);
        }

        states.len() as i32
    }
}