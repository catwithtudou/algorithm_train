use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>,mut k: i32) -> String {
        let mut cnt = HashMap::new();
        for s in &arr{
            *cnt.entry(s).or_insert(0) += 1;
        }
        for s in &arr{
            if cnt[s] == 1{
                k -= 1;
                if k==0 {
                    return s.clone();
                }
            }
        }
        String::new()
    }
}