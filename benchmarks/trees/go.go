package main

import "fmt"

type node struct{ left, right *node }

func build(depth int) *node {
	made := &node{}
	if depth > 0 {
		made.left = build(depth - 1)
		made.right = build(depth - 1)
	}
	return made
}

func count(of *node) int {
	if of == nil {
		return 0
	}
	return 1 + count(of.left) + count(of.right)
}

func main() {
	total := 0
	for round := 0; round < 20; round++ {
		total += count(build(15))
	}
	fmt.Println(total)
}
