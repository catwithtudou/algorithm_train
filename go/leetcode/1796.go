package leetcode

import "unicode"

func secondHighest(s string) int {
	mx, mx2 := '/', '/'
	for _, ch := range s {
		if !unicode.IsDigit(ch) {
			continue
		}
		if ch > mx {
			mx2 = mx
			mx = ch
		} else if ch < mx && ch > mx2 {
			mx2 = ch
		}
	}

	return int(mx2 - '0')
}
