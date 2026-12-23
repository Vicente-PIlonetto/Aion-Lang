package main

import (
	"fmt"
	"strconv"
	"strings"
)

func main() {
	words := []string{"red", "green", "blue", "black", "white", "gray", "pink"}
	parts := []string{}
	for i := 0; i < 300000; i++ {
		parts = append(parts, words[i%7]+strconv.Itoa(i%1000))
	}
	text := strings.Join(parts, " ")
	counts := map[string]int{}
	for _, word := range strings.Split(text, " ") {
		counts[word]++
	}
	fmt.Println(len(text), len(counts), counts["red0"])
}
