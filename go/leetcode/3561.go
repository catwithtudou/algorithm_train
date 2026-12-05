package leetcode

func isConsecutive(a, b byte) bool {
	res := abs(int(a) - int(b))
	return res == 1 || res == 25
}

func resultingString(s string) string {
	st := []byte{}

	for _, b := range s {

		if len(st) > 0 && isConsecutive(st[len(st)-1], byte(b)) {
			st = st[:len(st)-1]
		} else {
			st = append(st, byte(b))
		}
	}

	return string(st)
}
