package leetcode

func longestSubarray3738(nums []int) int {

	n := len(nums)

	if n == 1 {
		return 1
	}

	suf := make([]int, n)
	suf[n-1] = 1
	ans := 2
	for i := n - 2; i > 0; i-- {
		if nums[i] <= nums[i+1] {
			suf[i] = suf[i+1] + 1
			ans = max(ans, suf[i]+1)
		} else {
			suf[i] = 1
		}
	}

	pre := 1
	for i := 1; i < n-1; i++ {
		if nums[i-1] <= nums[i+1] {
			ans = max(ans, pre+suf[i+1]+1)
		}
		if nums[i-1] <= nums[i] {
			pre++
			ans = max(ans, pre+1)
		} else {
			pre = 1
		}
	}

	return ans
}
