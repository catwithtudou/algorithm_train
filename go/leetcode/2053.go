package leetcode

func kthDistinct(arr []string, k int) string {
	locIdx := make(map[string]int)

	for _, s := range arr {

		locIdx[s]++
	}

	for _, s := range arr {
		if locIdx[s] > 1 {
			continue
		}
		k--
		if k == 0 {
			return s
		}
	}

	return ""
}
