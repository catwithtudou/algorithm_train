package leetcode

import "math"

func minimumCost3500(nums []int, cost []int, k int) int64 {
	n := len(nums)
	s := make([]int, n+1)
	for i, x := range cost {
		s[i+1] = s[i] + x
	}

	f := make([]int, n+1)
	sumNum := 0
	for i, x := range nums {
		i++
		sumNum += x
		res := math.MaxInt
		for j := range i {
			res = min(res, f[j]+sumNum*(s[i]-s[j])+k*(s[n]-s[j]))
		}
		f[i] = res
	}

	return int64(f[n])
}
