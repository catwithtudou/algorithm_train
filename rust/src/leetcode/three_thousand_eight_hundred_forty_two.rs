pub struct Solution;

use std::collections::BTreeSet;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on = BTreeSet::new();

        for b in bulbs {
            if !on.insert(b) {
                on.remove(&b);
            }
        }

        on.into_iter().collect()
    }
}