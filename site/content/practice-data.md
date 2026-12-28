# Practice: data

Activities about lists, maps, structs, enums and errors.

Write each program in a file and start it with `isimud run`. Compare what it prints with what is here, and only then look at the solution. There are other good ways to write most of them.

What you finish is kept in this browser.

## Copy a list

<!-- high -->

```isimud predict
first = [1, 2, 3]
second = first
second[0] = 9
second.append(4)
println(first)
println(second)
```

```output
[1, 2, 3]
[9, 2, 3, 4]
```

<!-- medium -->

```isimud predict
levelDefine: medium

fn main() {
    let first: list[int] = [1, 2, 3]
    var second: list[int] = first
    second[0] = 9
    second.append(4)
    println(first)
    println(second)
}
```

```output
[1, 2, 3]
[9, 2, 3, 4]
```

<!-- low -->

```isimud predict
levelDefine: low

fn main() {
    let first: list[i32] = [1, 2, 3]
    var second: list[i32] = first
    second[0] = 9
    second.append(4)
    println(first)
    println(second)
}
```

```output
[1, 2, 3]
[9, 2, 3, 4]
```

<!-- all -->

If this surprised you, [Lists](lists.md) tells why.

## Match a value

<!-- high -->

```isimud predict
enum Order:
    Coffee(cups: int)
    Water

for order in [Order.Coffee(2), Order.Water, Order.Coffee(0)]:
    println(price(order))

fn price(order: Order) -> int:
    match order:
        Coffee(cups): return cups * 5
        Water: return 1
```

```output
10
1
0
```

<!-- medium -->

```isimud predict
levelDefine: medium

enum Order {
    Coffee(cups: int)
    Water
}

fn main() {
    for order in [Order.Coffee(2), Order.Water, Order.Coffee(0)] {
        println(price(order))
    }
}

fn int price(order: Order) {
    match order {
        Coffee(cups) => return cups * 5
        Water => return 1
    }
}
```

```output
10
1
0
```

<!-- low -->

```isimud predict
levelDefine: low

enum Order {
    Coffee(cups: i32)
    Water
}

fn main() {
    for order in [Order.Coffee(2), Order.Water, Order.Coffee(0)] {
        println(price(order))
    }
}

fn i32 price(order: Order) {
    match order {
        Coffee(cups) => return cups * 5
        Water => return 1
    }
}
```

```output
10
1
0
```

<!-- all -->

## Handle an error

<!-- high -->

```isimud predict
try:
    println("start")
    check(3)
    check(-1)
    println("end")
except error:
    println("caught: {error}")
println("after")

fn check(n: int):
    if n < 0: raise "{n} is negative"
    println("{n} is fine")
```

```output
start
3 is fine
caught: -1 is negative
after
```

<!-- medium -->

```isimud predict
levelDefine: medium

import std.string

fn main() {
    try {
        println("start")
        check(3)
        check(-1)
        println("end")
    } catch error {
        println("caught: {error}")
    }
    println("after")
}

fn check(n: int) throws {
    if n < 0 { throw "{n} is negative" }
    println("{n} is fine")
}
```

```output
start
3 is fine
caught: -1 is negative
after
```

<!-- low -->

```isimud predict
levelDefine: low

import std.string

fn main() {
    try {
        println("start")
        check(3)
        check(-1)
        println("end")
    } catch error {
        println("caught: {error}")
    }
    println("after")
}

fn check(n: i32) throws {
    if n < 0 { throw "{n} is negative" }
    println("{n} is fine")
}
```

```output
start
3 is fine
caught: -1 is negative
after
```

<!-- all -->

## Find the largest

Write a function that takes a list of numbers and returns the largest. Use it with `[4, 19, 7, 12]`.

```hint
Start with the first element as the largest, and change it when a larger one comes.
```

<!-- high -->

```isimud solution
fn largest(numbers: list[int]) -> int:
    best = numbers[0]
    for n in numbers:
        if n > best: best = n
    return best

println(largest([4, 19, 7, 12]))
```

```output
19
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn main() {
    println(largest([4, 19, 7, 12]))
}

fn int largest(numbers: list[int]) {
    var best: int = numbers[0]
    for n in numbers {
        if n > best { best = n }
    }
    return best
}
```

```output
19
```

<!-- low -->

```isimud solution
levelDefine: low

fn main() {
    println(largest([4, 19, 7, 12]))
}

fn i32 largest(numbers: list[i32]) {
    var best: i32 = numbers[0]
    for n in numbers {
        if n > best { best = n }
    }
    return best
}
```

```output
19
```

<!-- all -->

## Count votes

Count how often each name is in `["ana", "bia", "ana", "caio", "ana", "bia"]`, and print each name with its votes.

```hint
`votes.get(name, 0)` gives 0 for a name that is not there yet. A `for` over a map goes through its keys.
```

<!-- high -->

```isimud solution
votes: map[string, int] = {}
for name in ["ana", "bia", "ana", "caio", "ana", "bia"]:
    votes[name] = votes.get(name, 0) + 1
for name in votes: println("{name}: {votes[name]}")
```

```output
ana: 3
bia: 2
caio: 1
```

<!-- medium -->

```isimud solution
levelDefine: medium

import std.string

fn main() {
    var votes: map[string, int] = {}
    for name in ["ana", "bia", "ana", "caio", "ana", "bia"] {
        votes[name] = votes.get(name, 0) + 1
    }
    for name in votes { println("{name}: {votes[name]}") }
}
```

```output
ana: 3
bia: 2
caio: 1
```

<!-- low -->

```isimud solution
levelDefine: low

import std.string

fn main() {
    var votes: map[string, i32] = {}
    for name in ["ana", "bia", "ana", "caio", "ana", "bia"] {
        votes[name] = votes.get(name, 0) + 1
    }
    for name in votes { println("{name}: {votes[name]}") }
}
```

```output
ana: 3
bia: 2
caio: 1
```

<!-- all -->

## Add up a cart

Make a struct `Item` with a name, a price in cents and an amount. Fill a list with 2 breads of 350 and 3 apples of 120, and print the total.

```hint
Multiply the price of each item by its amount, and add the results.
```

<!-- high -->

```isimud solution
struct Item:
    name: string
    price: int
    amount: int

cart = [Item(name: "bread", price: 350, amount: 2), Item(name: "apple", price: 120, amount: 3)]
total = 0
for item in cart: total += item.price * item.amount
println("Total: {total}")
```

```output
Total: 1060
```

<!-- medium -->

```isimud solution
levelDefine: medium

import std.string

struct Item {
    name: string
    price: int
    amount: int
}

fn main() {
    let cart: list[Item] = [
        Item(name: "bread", price: 350, amount: 2),
        Item(name: "apple", price: 120, amount: 3),
    ]
    var total: int = 0
    for item in cart { total += item.price * item.amount }
    println("Total: {total}")
}
```

```output
Total: 1060
```

<!-- low -->

```isimud solution
levelDefine: low

import std.string

struct Item {
    name: string
    price: i32
    amount: i32
}

fn main() {
    let cart: list[Item] = [
        Item(name: "bread", price: 350, amount: 2),
        Item(name: "apple", price: 120, amount: 3),
    ]
    var total: i32 = 0
    for item in cart { total += item.price * item.amount }
    println("Total: {total}")
}
```

```output
Total: 1060
```

<!-- all -->

## Refuse a bad value

Write a function that returns the average of a list, and fails with the text `the list is empty` if there is nothing in it. Try it with `[7, 8, 9]` and with an empty list.

```hint
Test the length before you divide. The caller handles the error.
```

<!-- high -->

```isimud solution
fn average(grades: list[float]) -> float:
    if len(grades) == 0: raise "the list is empty"
    total = 0.0
    for grade in grades: total += grade
    return total / len(grades)

try:
    println(average([7, 8, 9]))
    println(average([]))
except error:
    println("Sorry: {error}")
```

```output
8.0
Sorry: the list is empty
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn main() {
    try {
        println(average([7, 8, 9]))
        println(average([]))
    } catch error {
        println("Sorry: {error}")
    }
}

fn float average(grades: list[float]) throws {
    if len(grades) == 0 { throw "the list is empty" }
    var total: float = 0.0
    for grade in grades { total += grade }
    return total / float(len(grades))
}
```

```output
8.0
Sorry: the list is empty
```

<!-- low -->

```isimud solution
levelDefine: low

fn main() {
    try {
        println(average([7, 8, 9]))
        println(average([]))
    } catch error {
        println("Sorry: {error}")
    }
}

fn f64 average(grades: list[f64]) throws {
    if len(grades) == 0 { throw "the list is empty" }
    var total: f64 = 0.0
    for grade in grades { total += grade }
    return total / len(grades) as f64
}
```

```output
8.0
Sorry: the list is empty
```

<!-- all -->

Go on with [objects](practice-objects.md), or read the [examples](examples.md) and change them.
