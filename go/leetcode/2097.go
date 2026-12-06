package leetcode

import "golang.org/x/exp/slices"

func validArrangement(pairs [][]int) [][]int {
	type edge struct{ to, i int }
	g := make(map[int][]edge)
	inDeg := make(map[int]int)
	for i, p := range pairs {
		x, y := p[0], p[1]
		g[x] = append(g[x], edge{y, i})
		inDeg[y]++
	}

	start := 0
	for i, to := range g {
		if len(to) == inDeg[i]+1 {
			start = i
			break
		}
		start = i
	}

	ans := make([][]int, 0, len(pairs))

	var dfs func(int)

	dfs = func(x int) {
		for len(g[x]) > 0 {
			e := g[x][0]
			g[x] = g[x][1:]
			dfs(e.to)
			ans = append(ans, pairs[e.i])
		}
	}

	dfs(start)

	slices.Reverse(ans)

	return ans
}
