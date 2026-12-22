# Control flow

## Choose with if

Conditions need no parentheses, but the braces are required. A condition is always a `bool`; numbers do not count as true or false.

```aion body
let temperature = 18
if temperature < 10 {
    print("cold")
} else if temperature < 25 {
    print("mild")
} else {
    print("hot")
}
```

```output
mild
```

Combine conditions with `&&` (and), `||` (or) and `!` (not). `&&` and `||` skip the right side when the left one already decides.

## Count with for

`for` runs its block once for each whole number of a range:

```aion body
for i in 0..3 {
    print(i)
}
for i in 1..=2 {
    print("included: {i}")
}
```

```output
0
1
2
included: 1
included: 2
```

`0..3` leaves out the end and `1..=2` includes it. If the start is past the end, the block does not run. To count down or in steps, use `while`.

## Repeat with while

```aion body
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
print("Reached 1 after {steps} steps")
```

```output
Reached 1 after 111 steps
```

## Repeat until break

`loop` runs until a `break`. `continue` skips to the next round. Both act on the innermost loop.

```aion body
var n = 0
loop {
    n += 1
    if n % 3 != 0 {
        continue
    }
    print(n)
    if n >= 9 {
        break
    }
}
```

```output
3
6
9
```
