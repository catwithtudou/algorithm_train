pub struct Solution;

impl Solution {
    pub fn sort_items(
        n: i32,
        m: i32,
        group: Vec<i32>,
        before_items: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        fn topological_sort(
            g: &[Vec<usize>],
            in_deg: &mut [usize],
            sub_nodes: &[usize],
        ) -> Option<Vec<usize>> {
            let mut order = Vec::with_capacity(sub_nodes.len());
            for &x in sub_nodes {
                if in_deg[x] == 0 {
                    order.push(x);
                }
            }

            let mut head = 0;
            while head < order.len() {
                let x = order[head];
                head += 1;
                for &y in &g[x] {
                    in_deg[y] -= 1;
                    if in_deg[y] == 0 {
                        order.push(y);
                    }
                }
            }

            if order.len() < sub_nodes.len() {
                None
            } else {
                Some(order)
            }
        }

        let n = n as usize;
        let mut m = m as usize;
        let mut group_items = vec![vec![]; m + n];
        let mut group_id = vec![0; n];

        for (i, &g) in group.iter().enumerate() {
            let id = if g < 0 {
                let new_id = m;
                m += 1;
                new_id
            } else {
                g as usize
            };
            group_id[i] = id;
            group_items[id].push(i);
        }

        let mut group_g = vec![vec![]; m];
        let mut group_in_deg = vec![0; m];
        let mut item_g = vec![vec![]; n];
        let mut item_in_deg = vec![0; n];

        for (x, items) in before_items.iter().enumerate() {
            let gx = group_id[x];
            for &y in items {
                let y = y as usize;
                let gy = group_id[y];
                if gx != gy {
                    group_g[gy].push(gx);
                    group_in_deg[gx] += 1;
                } else {
                    item_g[y].push(x);
                    item_in_deg[x] += 1;
                }
            }
        }

        let group_ids: Vec<usize> = (0..m).collect();
        let Some(group_order) = topological_sort(&group_g, &mut group_in_deg, &group_ids) else {
            return vec![];
        };

        let mut ans = Vec::with_capacity(n);
        for g in group_order {
            let Some(item_order) = topological_sort(&item_g, &mut item_in_deg, &group_items[g])
            else {
                return vec![];
            };
            ans.extend(item_order.into_iter().map(|x| x as i32));
        }

        ans
    }
}