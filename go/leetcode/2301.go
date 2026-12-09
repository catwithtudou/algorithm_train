package leetcode

func matchReplacement(s string, sub string, mappings [][]byte) bool {
	canReplace := ['z' + 1]['z' + 1]bool{}
	for _, p := range mappings {
		canReplace[p[0]][p[1]] = true
	}
next:
	for i := len(sub); i <= len(s); i++ {
		for j, ch := range s[i-len(sub) : i] {
			if sub[j] != byte(ch) && !canReplace[sub[j]][byte(ch)] {
				continue next
			}
		}
		return true
	}

	return false
}
