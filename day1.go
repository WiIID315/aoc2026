package main

import (
	"bufio"
	"fmt"
	"os"
	"sort"
	"strconv"
)

func main() {
	m := make(map[string]int)
	s := bufio.NewScanner(os.Stdin)
	for s.Scan() {
		m[s.Text()] += 1
	}

	type kv struct {
		Key   string
		Value int
	}

	var ss []kv
	for k, v := range m {
		ss = append(ss, kv{k, v})
	}

	// Part 1

	// sort.Slice(ss, func(i, j int) bool {
	// 	return ss[i].Value > ss[j].Value
	// })

	// ans := 1
	// for i := 0; i < 3; i++ {
	// 	val, _ := strconv.Atoi(ss[i].Key)
	// 	ans *= val
	// }
	// fmt.Print(ans)

	//Part 2
	sort.Slice(ss, func(i, j int) bool {
		return ss[i].Value < ss[j].Value
	})

	ans := 1
	for i := 0; i < 3; i++ {
		val, _ := strconv.Atoi(ss[i].Key)
		ans *= val
	}
	fmt.Print(ans)
}
