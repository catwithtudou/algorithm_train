pub struct Solution;

impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let m = land.len();
        let n = land[0].len();
        let mut ans = vec![];

        for (i,row) in land.iter().enumerate() {
            for (j,&x) in row.iter().enumerate() {
                if x == 0 || j>0 && row[j-1] > 0 || i>0 && land[i-1][j] > 0 {
                    continue
                }
                let mut r = i;
                while r+1 < m && land[r+1][j] > 0 {
                    r += 1;
                }
                let mut c = j;
                while c+1 < n && row[c+1] > 0 {
                    c += 1;
                }
                ans.push(vec![i as i32,j as i32,r as i32,c as i32]);
            }
        }
        ans
    }
}