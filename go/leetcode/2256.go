package leetcode

import "math"

func minimumAverageDifference(nums []int) (ans int) {
	total := 0
	n := len(nums)
	for _, x := range nums {
		total += x
	}

	s := 0
	minDiff := math.MaxInt
	for i, x := range nums[:n-1] {
		s += x
		diff := abs(s/(i+1) - (total-s)/(n-1-i))
		if diff < minDiff {
			minDiff = diff
			ans = i
		}
	}

	diff := total / n
	if diff < minDiff {
		ans = n - 1
	}

	return ans
}
