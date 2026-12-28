# Control flow

## Choose with if

<!-- high -->

A condition is a `bool`. As in Python, a number counts as true if it is not zero, and a text, a list or a map if there is something in it.

<!-- medium low -->

A condition is always a `bool`; numbers do not count as true or false.

<!-- high -->

```isimud
temperature = 18
if temperature < 10:
    println("cold")
elif temperature < 25:
    println("mild")
else:
    println("hot")
```

```output
mild
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let temperature = 18
    if temperature < 10 {
        println("cold")
    } else if temperature < 25 {
        println("mild")
    } else {
        println("hot")
    }
}
```

```output
mild
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let temperature: i32 = 18
    if temperature < 10 {
        println("cold")
    } else if temperature < 25 {
        println("mild")
    } else {
        println("hot")
    }
}
```

```output
mild
```

<!-- high -->

Combine conditions with `and`, `or` and `not`. `and` and `or` skip the right side when the left one already decides.

<!-- medium low -->

Combine conditions with `&&`, `||` and `!`. `&&` and `||` skip the right side when the left one already decides. A condition needs no parentheses, and its block always has braces.

<!-- all -->

## Choose a value

An `if` can also give a value, in one line:

<!-- high -->

```isimud
age = 15
price = 5 if age < 18 else 10
println(price)
```

```output
5
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let age = 15
    let price = 5 if age < 18 else 10
    println(price)
}
```

```output
5
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let age: i32 = 15
    let price: i32 = 5 if age < 18 else 10
    println(price)
}
```

```output
5
```

<!-- all -->

## Count with for

`for` runs its block once for each whole number of a range:

<!-- high -->

```isimud
for i in 0..3:
    println(i)
for i in 1..=2:
    println("included: {i}")
```

```output
0
1
2
included: 1
included: 2
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    for i in 0..3 {
        println(i)
    }
    for i in 1..=2 {
        println("included: {i}")
    }
}
```

```output
0
1
2
included: 1
included: 2
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    for i in 0..3 {
        println(i)
    }
    for i in 1..=2 {
        println("included: {i}")
    }
}
```

```output
0
1
2
included: 1
included: 2
```

<!-- all -->

`0..3` leaves out the end and `1..=2` includes it. If the start is past the end, the block does not run. 
<!-- high -->

`range` is there too, as in Python, and can take steps or go down:

```isimud
for i in range(10, 0, -4): println(i)
```

```output
10
6
2
```

The `for` of C works too. It has a start, a condition and what happens after each round. `i++` adds 1 and `i--` takes 1 away:

```isimud
for i = 0; i < 3; i++:
    println(i)
for a, b = 0, 1; a < 5; a, b = b, a + b:
    println("Fibonacci: {a}")
```

```output
0
1
2
Fibonacci: 0
Fibonacci: 1
Fibonacci: 1
Fibonacci: 2
Fibonacci: 3
```

A variable that starts in a `for` ends with it. To use it afterwards, give it a value before the loop.

<!-- medium low -->

To count in steps or down, use the `for` of C. It has a start, a condition and what happens after each round:

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    for var i = 10; i > 0; i -= 4 {
        println(i)
    }
}
```

```output
10
6
2
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    for i: i32 = 10; i > 0; i -= 4 {
        println(i)
    }
}
```

```output
10
6
2
```

<!-- all -->

## Go through values

`for` also goes through the elements of a [list](lists.md), the letters of a [string](strings.md) and the keys of a [map](maps.md). Two names also give the position of an element, or the value of a key:

<!-- high -->

```isimud
for index, name in enumerate(["Ana", "Leo"]):
    println("{index}: {name}")

ages = {"Ana": 30, "Leo": 25}
for name, age in ages.items():
    println("{name} is {age}")
```

```output
0: Ana
1: Leo
Ana is 30
Leo is 25
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

fn main() {
    for index, name in ["Ana", "Leo"] {
        println("{index}: {name}")
    }
    let ages = {"Ana": 30, "Leo": 25}
    for name, age in ages {
        println("{name} is {age}")
    }
}
```

```output
0: Ana
1: Leo
Ana is 30
Leo is 25
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let sizes: list[i32] = [20, 35]
    for index, size in sizes {
        println("{index}: {size}")
    }
    let squares: map[i32, i32] = {2: 4, 3: 9}
    for number, square in squares {
        println("{number} times itself is {square}")
    }
}
```

```output
0: 20
1: 35
2 times itself is 4
3 times itself is 9
```

<!-- all -->

An object can give its values one at a time, so they do not have to be in memory together. `for` calls its `next`, which goes to the next value and tells whether there is one, and then its `item`, which gives it. The rows of a [database](std-db.md) work this way:

<!-- high -->

```isimud
class Halves:
    value: int
    fn init(self, start: int): self.value = start * 2
    fn next(self) -> bool:
        self.value = self.value // 2
        return self.value > 0
    fn item(self) -> int: return self.value

for n in Halves(10): println(n)
```

```output
10
5
2
1
```

<!-- medium -->

```isimud
levelDefine: medium

class Halves {
    value: int
    fn init(self, start: int) { self.value = start * 2 }
    fn bool next(self) {
        self.value /= 2
        return self.value > 0
    }
    fn int item(self) { return self.value }
}

fn main() {
    for n in Halves(10) { println(n) }
}
```

```output
10
5
2
1
```

<!-- low -->

```isimud
levelDefine: low

class Halves {
    value: i32
    fn init(self, start: i32) { self.value = start * 2; }
    fn bool next(self) {
        self.value /= 2;
        return self.value > 0;
    }
    fn i32 item(self) { return self.value; }
}

fn main() {
    for n in Halves(10) { println(n); }
}
```

```output
10
5
2
1
```

<!-- all -->

## Repeat with while

<!-- high -->

```isimud
n = 27
steps = 0
while n != 1:
    if n % 2 == 0:
        n //= 2
    else:
        n = 3 * n + 1
    steps += 1
println("Reached 1 after {steps} steps")
```

```output
Reached 1 after 111 steps
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var n = 27
    var steps = 0
    while n != 1 {
        if n % 2 == 0 {
            n /= 2
        } else {
            n = 3 * n + 1
        }
        steps += 1
    }
    println("Reached 1 after {steps} steps")
}
```

```output
Reached 1 after 111 steps
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var n: i32 = 27
    var steps: i32 = 0
    while n != 1 {
        if n % 2 == 0 {
            n /= 2
        } else {
            n = 3 * n + 1
        }
        steps += 1
    }
    println("Reached 1 after {steps} steps")
}
```

```output
Reached 1 after 111 steps
```

<!-- all -->

## Repeat until break

`loop` runs until a `break`, and so does `while true`. `continue` skips to the next round. Both act on the innermost loop.

<!-- high -->

```isimud
n = 0
loop:
    n += 1
    if n % 3 != 0:
        continue
    println(n)
    if n >= 9:
        break
```

```output
3
6
9
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var n = 0
    loop {
        n += 1
        if n % 3 != 0 { continue }
        println(n)
        if n >= 9 { break }
    }
}
```

```output
3
6
9
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var n: i32 = 0
    loop {
        n += 1
        if n % 3 != 0 { continue }
        println(n)
        if n >= 9 { break }
    }
}
```

```output
3
6
9
```

<!-- all -->

## Run at least once

`do` runs its block before it looks at the condition.

<!-- high -->

```isimud
n = 1
do:
    n *= 3
    println(n)
while n < 20
```

```output
3
9
27
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var n = 1
    do {
        n *= 3
        println(n)
    } while n < 20
}
```

```output
3
9
27
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var n: i32 = 1
    do {
        n *= 3
        println(n)
    } while n < 20
}
```

```output
3
9
27
```

<!-- all -->

## Leave a loop around the loop

Write a name before a loop, and `break` and `continue` can use it from inside other loops.

<!-- high -->

```isimud
search: for a in 1..10:
    for b in 1..10:
        if a * b == 42:
            println("{a} times {b}")
            break search
```

```output
6 times 7
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    search: for a in 1..10 {
        for b in 1..10 {
            if a * b == 42 {
                println("{a} times {b}")
                break search
            }
        }
    }
}
```

```output
6 times 7
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    search: for a in 1..10 {
        for b in 1..10 {
            if a * b == 42 {
                println("{a} times {b}")
                break search
            }
        }
    }
}
```

```output
6 times 7
```

<!-- all -->

<!-- high -->

## When no break came

The `else` after a `for` or `while` runs when the loop ends without a `break`, as in Python.

```isimud
names = ["Ana", "Bia"]
for name in names:
    if name == "Caio":
        println("found")
        break
else:
    println("not there")
```

```output
not there
```

<!-- all -->

## Choose a case with switch

`switch` runs the case that has the value, or `default` if none has. A case can list several values or a range.

<!-- high -->

```isimud
for day in 1..=7:
    switch day:
        case 1: println("back to work")
        case 2..=5: println("day {day}")
        case 6, 7: println("weekend")
```

```output
back to work
day 2
day 3
day 4
day 5
weekend
weekend
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    for day in 1..=7 {
        switch day {
            case 1: println("back to work")
            case 2..=5: println("day {day}")
            case 6, 7: println("weekend")
        }
    }
}
```

```output
back to work
day 2
day 3
day 4
day 5
weekend
weekend
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    for day in 1..=7 {
        switch day {
            case 1: println("back to work")
            case 2..=5: println("day {day}")
            case 6, 7: println("weekend")
        }
    }
}
```

```output
back to work
day 2
day 3
day 4
day 5
weekend
weekend
```

<!-- all -->

A case never goes on with the next one, so it needs no `break` at its end. A `break` inside of a case leaves the `switch`, and `continue` goes on with the loop around it.

[`match`](enums.md) looks the same, but the compiler makes sure that no value is forgotten. Use it for enums.
