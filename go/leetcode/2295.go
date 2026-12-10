package leetcode

func arrayChange(nums []int, operations [][]int) []int {

	pos := make(map[int]int, len(nums))

	for i, x := range nums {
		pos[x] = i
	}

	for _, op := range operations {
		old, new := op[0], op[1]
		i := pos[old]
		delete(pos, old)
		pos[new] = i
		nums[i] = new
	}

	return nums
}
