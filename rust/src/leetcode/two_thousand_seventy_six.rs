pub struct Solution;


impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        // 局部函数实现带路径压缩的查找（Rust 闭包不支持直接递归）
        fn find(fa: &mut [usize], x: usize) -> usize {
            if fa[x] != x {
                fa[x] = find(fa, fa[x]);
            }
            fa[x]
        }

        // 初始化并查集
        let mut fa: Vec<usize> = (0..n as usize).collect();
        let mut ans = vec![false; requests.len()];

        'next: for (i, req) in requests.iter().enumerate() {
            let u = find(&mut fa, req[0] as usize);
            let v = find(&mut fa, req[1] as usize);

            // 暴力检查是否违反限制
            for r in &restrictions {
                let x = find(&mut fa, r[0] as usize);
                let y = find(&mut fa, r[1] as usize);
                if (x == u && y == v) || (x == v && y == u) {
                    continue 'next; // 不能连边
                }
            }

            // 可以连边，合并并查集
            fa[u] = v;
            ans[i] = true;
        }

        ans
    }
}