package leetcode

func canMakeSubsequence(s string, t string) bool {
	n, m := len(s), len(t)

	suf := make([]int, m+1)
	suf[m] = n
	j := n
	for i := m - 1; i >= 0; i-- {
		if s[j-1] == t[i] {
			j--
			if j == 0 {
				return true
			}
		}
		suf[i] = j
	}

	pre := -1
	for i, ch := range t {
		if pre+2 == suf[i+1] {
			return true
		}

		if s[pre+1] == byte(ch) {
			pre++
		}
	}

	return false

}
