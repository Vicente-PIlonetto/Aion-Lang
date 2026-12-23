package main

import "fmt"

func main() {
	counts := map[int64]int64{}
	var seed int64 = 42
	for i := 0; i < 1000000; i++ {
		seed = (seed*1103515245 + 12345) % 2147483648
		counts[seed%200000]++
	}
	var most int64
	for _, count := range counts {
		if count > most {
			most = count
		}
	}
	fmt.Println(len(counts), most)
}
