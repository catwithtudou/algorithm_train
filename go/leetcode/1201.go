package leetcode

import "sort"

func nthUglyNumber(n int, a int, b int, c int) int {
	lcmAB := lcm(a, b)
	lcmAC := lcm(a, c)
	lcmBC := lcm(b, c)
	lcmABC := lcm(lcmAB, c)
	right := min(min(a, min(b, c))*n, 2e9)
	return sort.Search(right, func(x int) bool {
		return x/a+x/b+x/c-x/lcmAB-x/lcmAC-x/lcmBC+x/lcmABC >= n
	})
}
