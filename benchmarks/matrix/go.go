package main

import "fmt"

func matrix(size, seed int) [][]float64 {
	rows := [][]float64{}
	for i := 0; i < size; i++ {
		row := []float64{}
		for j := 0; j < size; j++ {
			row = append(row, float64((i*seed+j)%100))
		}
		rows = append(rows, row)
	}
	return rows
}

func main() {
	size := 200
	a, b := matrix(size, 3), matrix(size, 7)
	total := 0.0
	product := [][]float64{}
	for i := 0; i < size; i++ {
		row := []float64{}
		for j := 0; j < size; j++ {
			sum := 0.0
			for k := 0; k < size; k++ {
				sum += a[i][k] * b[k][j]
			}
			row = append(row, sum)
		}
		product = append(product, row)
	}
	for _, row := range product {
		for _, x := range row {
			total += x
		}
	}
	fmt.Println(int64(total))
}
