package leetcode

import "slices"

func countPyramids(grid [][]int) int {
	ans := solveCountPyramids(grid)
	slices.Reverse(grid)
	ans += solveCountPyramids(grid)
	return ans
}

func solveCountPyramids(grid [][]int) int {
	m, n := len(grid), len(grid[0])
	memo := make([][]int, m)
	for i := range memo {
		memo[i] = make([]int, n)
	}

	var dfs func(int, int) int
	dfs = func(i, j int) int {
		if i == m || j < 0 || j == n || grid[i][j] == 0 {
			return 0
		}

		p := &memo[i][j]
		if *p == 0 {
			*p = min(min(dfs(i+1, j), dfs(i+1, j+1)), dfs(i+1, j-1)) + 1
		}
		return *p
	}

	ans := 0
	for i := range m {
		for j := range n {
			ans += max(0, dfs(i, j)-1)
		}
	}
	return ans
}
