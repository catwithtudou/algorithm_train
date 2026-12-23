package leetcode

func appealSum(s string) (ans int64) {
	last := [26]int{}
	for i := range last {
		last[i] = -1
	}
	n := len(s)
	for i, ch := range s {
		ch -= 'a'
		ans += int64(i-last[ch]) * int64(n-i)
		last[ch] = i
	}
	return
}
