package leetcode

func sortItems(n int, m int, group []int, beforeItems [][]int) (ans []int) {

	groupItems := make([][]int, m+n)
	for i, g := range group {
		if g < 0 {
			group[i] = m
			g = m
			m++
		}
		groupItems[g] = append(groupItems[g], i)
	}

	groupG := make([][]int, m)
	groupInDeg := make([]int, m)
	itemG := make([][]int, n)
	itemInDeg := make([]int, n)

	for x, items := range beforeItems {
		gx := group[x]
		for _, y := range items {
			gy := group[y]
			if gx != gy {
				groupG[gy] = append(groupG[gy], gx)
				groupInDeg[gx]++
			} else {
				itemG[y] = append(itemG[y], x)
				itemInDeg[x]++
			}

		}
	}

	groupIDs := make([]int, m)
	for i := range groupIDs {
		groupIDs[i] = i
	}

	groupOrder := topologicalSort(groupG, groupInDeg, groupIDs)
	if groupOrder == nil {
		return
	}

	for _, i := range groupOrder {
		itemOrder := topologicalSort(itemG, itemInDeg, groupItems[i])
		if itemOrder == nil {
			return
		}
		ans = append(ans, itemOrder...)
	}

	return
}

func topologicalSort(g [][]int, inDeg []int, subNodes []int) []int {
	n := len(subNodes)
	q := make([]int, 0, n)
	topoOrder := q
	for _, x := range subNodes {
		if inDeg[x] == 0 { // 节点 x 没有依赖，加入拓扑序
			q = append(q, x)
		}
	}

	for len(q) > 0 {
		x := q[0]
		q = q[1:]
		// 节点 y 依赖节点 x
		for _, y := range g[x] {
			inDeg[y]--         // y 的依赖数量减一
			if inDeg[y] == 0 { // y 的依赖都排在 y 的左边了，可以排 y
				q = append(q, y)
			}
		}
	}

	if cap(q) > 0 { // 有节点没入队，说明图中有环
		return nil
	}
	return topoOrder[:n]
}
