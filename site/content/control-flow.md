# Control flow

## Choose with if

<!-- high -->

A condition is a `bool`. As in Python, a number counts as true if it is not zero, and a text, a list or a map if there is something in it.

<!-- medium low -->

A condition is always a `bool`; numbers do not count as true or false.

<!-- high -->

```aion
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

```aion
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

```aion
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

```aion
age = 15
price = 5 if age < 18 else 10
println(price)
```

```output
5
```

<!-- medium -->

```aion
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

```aion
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

```aion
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

```aion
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

```aion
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

```aion
for i in range(10, 0, -4): println(i)
```

```output
10
6
2
```

The `for` of C works too. It has a start, a condition and what happens after each round. `i++` adds 1 and `i--` takes 1 away:

```aion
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

```aion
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

```aion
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

```aion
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

```aion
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

```aion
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

## Repeat with while

<!-- high -->

```aion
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

```aion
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

```aion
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

`loop` runs until a `break`. `continue` skips to the next round. Both act on the innermost loop.

<!-- high -->

```aion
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

```aion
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

```aion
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
