package leetcode

func findFarmland(land [][]int) [][]int {
	m, n := len(land), len(land[0])
	var ans [][]int

	for i, row := range land {
		for j, x := range row {
			if x == 0 || j > 0 && row[j-1] > 0 || i > 0 && land[i-1][j] > 0 {
				continue
			}
			r := i
			for r+1 < m && land[r+1][j] > 0 {
				r++
			}
			c := j
			for c+1 < n && row[c+1] > 0 {
				c++
			}
			ans = append(ans, []int{i, j, r, c})
		}
	}

	return ans
}
