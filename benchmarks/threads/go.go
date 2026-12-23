package main

import "fmt"

func countPrimes(start, end int, out chan int) {
	count := 0
	for n := start; n < end; n++ {
		isPrime := n > 1
		for divisor := 2; divisor*divisor <= n; divisor++ {
			if n%divisor == 0 {
				isPrime = false
				break
			}
		}
		if isPrime {
			count++
		}
	}
	out <- count
}

func main() {
	out := make(chan int)
	for i := 0; i < 80; i++ {
		go countPrimes(i*5000, (i+1)*5000, out)
	}
	total := 0
	for i := 0; i < 80; i++ {
		total += <-out
	}
	fmt.Println(total)
}
