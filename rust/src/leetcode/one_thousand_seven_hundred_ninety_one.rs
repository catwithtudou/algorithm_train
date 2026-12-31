pub struct Solution;

impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let x = edges[0][0];
        if x == edges[1][0] || x == edges[1][1] {
            return x;
        }
        edges[0][1]
    }
}