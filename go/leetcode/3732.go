package leetcode

func maxProduct3732(nums []int) int64 {
	mx, mx2 := 0, 0
	for _, v := range nums {
		v = abs(v)
		if v > mx {
			mx2 = mx
			mx = v
		} else if v > mx2 {
			mx2 = v
		}
	}
	return int64(mx * mx2 * 1e5)
}
