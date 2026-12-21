package leetcode

import "unicode"

func possiblyEquals(s1 string, s2 string) bool {
	const bias = 999
	const mx = bias*2 + 1

	n, m := len(s1), len(s2)

	vis := make([][][mx]bool, n+1)

	for i := range vis {
		vis[i] = make([][mx]bool, m+1)
	}

	var dfs func(int, int, int) bool

	dfs = func(i, j, d int) bool {
		if i == n && j == m {
			return d == 0
		}

		if vis[i][j][d+bias] {
			return false
		}

		vis[i][j][d+bias] = true

		if i < n && unicode.IsDigit(rune(s1[i])) {
			x := 0
			for k := i; k < n && unicode.IsDigit(rune(s1[k])); k++ {
				x = x*10 + int(s1[k]-'0')
				if dfs(k+1, j, d+x) {
					return true
				}
			}
			return false
		}

		if j < m && unicode.IsDigit(rune(s2[j])) {
			x := 0
			for k := j; k < m && unicode.IsDigit(rune(s2[k])); k++ {
				x = x*10 + int(s2[k]-'0')
				if dfs(i, k+1, d-x) {
					return true
				}
			}
			return false
		}

		if d < 0 {
			return i < n && dfs(i+1, j, d+1)
		}

		if d > 0 {
			return j < m && dfs(i, j+1, d-1)
		}

		return i < n && j < m && s1[i] == s2[j] && dfs(i+1, j+1, 0)
	}

	return dfs(0, 0, 0)
}
