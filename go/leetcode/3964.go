package leetcode

func minLights(lights []int) (ans int) {

	n := len(lights)

	diff := make([]int, n+1)

	for i, v := range lights {
		if v > 0 {
			diff[max(i-v, 0)]++
			diff[min(i+v+1, n)]--
		}
	}

	sumD := 0

	for i, d := range diff[:n] {
		sumD += d
		if sumD == 0 {
			ans++
			sumD++
			diff[min(i+3, n)]--
		}
	}

	return
}
