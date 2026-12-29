package leetcode

import (
	"math/bits"
	"slices"
)

func maxProfit3530(n int, edges [][]int, score []int) (ans int) {
	if len(edges) == 0 {
		slices.Sort(score)
		for i, s := range score {
			ans += s * (i + 1)
		}
		return
	}

	pre := make([]int, n)
	for _, e := range edges {
		pre[e[1]] |= 1 << e[0]
	}

	memo := make([]int, 1<<n)
	var dfs func(s int) int
	dfs = func(s int) (res int) {
		m := &memo[s]
		if *m > 0 {
			return *m
		}
		defer func() { *m = res }()

		i := bits.OnesCount(uint(s))
		for j, p := range pre {
			if s>>j&1 == 0 && s|p == s {
				res = max(res, dfs(s|1<<j)+score[j]*(i+1))
			}
		}

		return
	}

	return dfs(0)
}
