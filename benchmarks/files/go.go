package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	lines := []string{}
	for i := 0; i < 300000; i++ {
		lines = append(lines, strconv.Itoa(i*7%100003))
	}
	if err := os.WriteFile("numbers.txt", []byte(strings.Join(lines, "\n")), 0o644); err != nil {
		panic(err)
	}
	file, err := os.Open("numbers.txt")
	if err != nil {
		panic(err)
	}
	total := 0
	for scanner := bufio.NewScanner(file); scanner.Scan(); {
		number, err := strconv.Atoi(scanner.Text())
		if err != nil {
			panic(err)
		}
		total += number
	}
	file.Close()
	os.Remove("numbers.txt")
	fmt.Println(total)
}
