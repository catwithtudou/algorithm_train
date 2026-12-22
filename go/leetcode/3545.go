package leetcode

import (
	"slices"
)

func minDeletion3545(s string, k int) (ans int) {
	cnt := [26]int{}
	for _, c := range s {
		cnt[c-'a']++
	}

	slices.Sort(cnt[:])

	for _, c := range cnt[:26-k] {
		ans += c
	}

	return
}
