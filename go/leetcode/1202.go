package leetcode

import "golang.org/x/exp/slices"

func smallestStringWithSwaps(s string, pairs [][]int) string {
	n := len(s)
	g := make([][]int, n)
	for _, p := range pairs {
		x, y := p[0], p[1]
		g[x] = append(g[x], y)
		g[y] = append(g[y], x)
	}

	vis := make([]bool, n)
	idx := []int{}

	var dfs func(int)
	dfs = func(x int) {
		vis[x] = true
		idx = append(idx, x)
		for _, y := range g[x] {
			if !vis[y] {
				dfs(y)
			}
		}
	}

	ans := make([]byte, n)
	for start, b := range vis {
		if b {
			continue
		}

		idx = idx[:0]
		dfs(start)
		slices.Sort(idx)

		t := make([]byte, len(idx))
		for i, j := range idx {
			t[i] = s[j]
		}
		slices.Sort(t)

		for i, ch := range t {
			ans[idx[i]] = ch
		}
	}

	return string(ans)
}
