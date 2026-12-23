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

`0..3` leaves out the end and `1..=2` includes it. If the start is past the end, the block does not run. To count down or in steps, use `while`.

`for` also goes through the elements of a [list](lists.md) and the keys of a [map](maps.md).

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
