package main

import "fmt"

func sift(items []int64, start, end int) {
	root := start
	for 2*root+1 < end {
		child := 2*root + 1
		if child+1 < end && items[child] < items[child+1] {
			child++
		}
		if items[root] >= items[child] {
			break
		}
		items[root], items[child] = items[child], items[root]
		root = child
	}
}

func main() {
	count := 500000
	var seed int64 = 42
	items := []int64{}
	for i := 0; i < count; i++ {
		seed = (seed*1103515245 + 12345) % 2147483648
		items = append(items, seed)
	}
	for start := count/2 - 1; start >= 0; start-- {
		sift(items, start, count)
	}
	for end := count - 1; end > 0; end-- {
		items[0], items[end] = items[end], items[0]
		sift(items, 0, end)
	}
	fmt.Println(items[0], items[250000], items[499999])
}
