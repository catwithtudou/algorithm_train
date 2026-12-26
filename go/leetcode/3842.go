package leetcode

import "slices"

func toggleLightBulbs(bulbs []int) (ans []int) {

	cnt := make(map[int]int)

	for _, b := range bulbs {
		cnt[b] ^= 1
	}

	for i, c := range cnt {
		if c > 0 {
			ans = append(ans, i)
		}
	}

	slices.Sort(ans)

	return
}
