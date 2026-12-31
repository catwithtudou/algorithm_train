package leetcode

func findCenter(edges [][]int) int {
	deg := map[int]int{}
	for _, e := range edges {
		x, y := e[0], e[1]
		deg[x]++
		if deg[x] > 1 {
			return x
		}
		deg[y]++
		if deg[y] > 1 {
			return y
		}
	}
	return -1
}
