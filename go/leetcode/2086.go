package leetcode

func minimumBuckets(hamsters string) (ans int) {
	lastFood := -2

	for i, ch := range hamsters {
		if ch == '.' {
			continue
		}

		if lastFood == i-1 {

		} else if i < len(hamsters)-1 && hamsters[i+1] == '.' {
			lastFood = i + 1
			ans++
		} else if i > 0 && hamsters[i-1] == '.' {
			ans++
		} else {
			return -1
		}
	}

	return
}
