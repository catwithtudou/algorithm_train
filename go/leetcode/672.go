package leetcode

import "math/bits"

func flipLights(n int, presses int) int {
	mask := 1<<min(n, 6) - 1
	flips := []int{0b111111 & mask, 0b101010 & mask, 0b010101 & mask, 0b001001 & mask}

	state := make(map[int]struct{})

	for i := range 1 << len(flips) {
		k := bits.OnesCount(uint(i))

		if k <= presses && (presses-k)%2 == 0 {
			st := 0
			for j, flip := range flips {
				if i>>j&1 > 0 {
					st ^= flip
				}
			}
			state[st] = struct{}{}
		}
	}

	return len(state)
}
