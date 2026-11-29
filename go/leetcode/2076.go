package leetcode

func friendRequests(n int, restrictions [][]int, requests [][]int) []bool {
	fa := make([]int, n)
	for i := range fa {
		fa[i] = i
	}

	var find func(int) int
	find = func(x int) int {
		if fa[x] != x {
			fa[x] = find(fa[x])
		}
		return fa[x]
	}

	ans := make([]bool, len(requests))

next:

	for i, req := range requests {
		u, v := find(req[0]), find(req[1])

		for _, r := range restrictions {
			x, y := find(r[0]), find(r[1])
			if x == u && y == v || x == v && y == u {
				continue next
			}
		}

		fa[u] = v
		ans[i] = true
	}

	return ans
}
