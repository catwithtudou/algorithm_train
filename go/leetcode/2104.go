package leetcode

func subArrayRanges(nums []int) (ans int64) {

	for i, num := range nums {
		mi, ma := num, num
		for _, v := range nums[i+1:] {
			if v < mi {
				mi = v
			}
			if v > ma {
				ma = v
			}
			ans += int64(ma - mi)
		}
	}

	return
}
