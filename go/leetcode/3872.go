package leetcode

import "slices"

func longestArithmetic(nums []int) (ans int) {
	n := len(nums)
	pre := calcLongestArithmetic(nums)
	ans = slices.Max(pre) + 1
	if ans >= n {
		return n
	}

	slices.Reverse(nums)
	suf := calcLongestArithmetic(nums)
	slices.Reverse(suf)
	slices.Reverse(nums)

	for i := 1; i < n-1; i++ {
		d2 := nums[i+1] - nums[i-1]
		if d2%2 != 0 {
			continue
		}

		left := i > 1 && nums[i-1]-nums[i-2] == d2/2
		right := i+2 < n && nums[i+2]-nums[i+1] == d2/2

		if left && right {
			ans = max(ans, pre[i-1]+1+suf[i+1])
		} else if left {
			ans = max(ans, pre[i-1]+2)
		} else if right {
			ans = max(ans, suf[i+1]+2)
		}
	}

	return ans
}

func calcLongestArithmetic(nums []int) []int {
	n := len(nums)
	pre := make([]int, n)
	pre[0] = 1
	pre[1] = 2
	for i := 2; i < n; i++ {
		if nums[i-2]+nums[i] == nums[i-1]*2 { // 三个数等差
			pre[i] = pre[i-1] + 1
		} else {
			pre[i] = 2
		}
	}
	return pre
}
