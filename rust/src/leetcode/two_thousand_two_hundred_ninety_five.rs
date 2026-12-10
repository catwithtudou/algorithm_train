pub struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut pos: HashMap<i32, usize> = nums
            .iter()
            .enumerate()
            .map(|(i, &x)| (x, i))
            .collect();

        for op in operations {
            let old = op[0];
            let new = op[1];

            let i = pos.remove(&old).unwrap();
            pos.insert(new, i);
            nums[i] = new;
        }

        nums
    }
}