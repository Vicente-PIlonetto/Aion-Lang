package main

import "fmt"

type Shape interface{ area() int64 }
type Square struct{ side int64 }
type Box struct{ width, height int64 }

func (s *Square) area() int64 { return s.side * s.side }
func (b *Box) area() int64    { return b.width * b.height }

func main() {
	shapes := []Shape{}
	seed := int64(42)
	for i := int64(0); i < 1000; i++ {
		seed = (seed*1103515245 + 12345) % 2147483648
		if seed/65536%2 == 0 {
			shapes = append(shapes, &Square{i % 10})
		} else {
			shapes = append(shapes, &Box{i % 10, 3})
		}
	}
	total := int64(0)
	for round := 0; round < 20000; round++ {
		for _, shape := range shapes {
			total += shape.area()
		}
	}
	fmt.Println(total)
}
