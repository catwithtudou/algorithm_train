package leetcode

func isPrefixString(s string, words []string) bool {
	sum := 0
	n := len(s)
	for _, word := range words {
		sum += len(word)

		if sum > n || word != s[sum-len(word):sum] {
			return false
		}

		if sum == n {
			return true
		}
	}

	return false
}
