package main

import "fmt"

func main() {
	count := int64(100000)
	seed := int64(42)
	edges := [][]int64{}
	for node := int64(0); node < count; node++ {
		ends := []int64{}
		for i := 0; i < 5; i++ {
			seed = (seed*1103515245 + 12345) % 2147483648
			ends = append(ends, seed%count)
		}
		edges = append(edges, ends)
	}
	total := int64(0)
	for start := int64(0); start < 10; start++ {
		distances := make([]int64, count)
		for i := range distances {
			distances[i] = -1
		}
		distances[start] = 0
		queue := []int64{start}
		for next := 0; next < len(queue); next++ {
			node := queue[next]
			for _, end := range edges[node] {
				if distances[end] < 0 {
					distances[end] = distances[node] + 1
					queue = append(queue, end)
				}
			}
		}
		for _, distance := range distances {
			total += distance
		}
	}
	fmt.Println(total)
}
