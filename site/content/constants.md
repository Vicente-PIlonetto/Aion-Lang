# Constants

A constant is a name for a value that never changes. Its value is found while compiling, so it costs nothing when the program runs:

<!-- high -->

```isimud
const LIMIT = 3
const NAMES = ["Ana", "Leo", "Rui"]
const SECONDS = 24 * 60 * 60

for i in 0..LIMIT:
    println(NAMES[i])
println(SECONDS)
```

```output
Ana
Leo
Rui
86400
```

<!-- medium -->

```isimud
levelDefine: medium

const LIMIT = 3
const NAMES = ["Ana", "Leo", "Rui"]
const SECONDS = 24 * 60 * 60

fn main() {
    for i in 0..LIMIT {
        println(NAMES[i])
    }
    println(SECONDS)
}
```

```output
Ana
Leo
Rui
86400
```

<!-- low -->

```isimud
levelDefine: low

const LIMIT: i32 = 3
const CODES: [i32; LIMIT] = [7, 8, 9]
const SECONDS: i64 = 24 * 60 * 60

fn main() {
    for i in 0..LIMIT {
        println(CODES[i])
    }
    println(SECONDS)
}
```

```output
7
8
9
86400
```

<!-- all -->

Constants go outside functions, or in a [type](classes.md#functions-and-constants-of-the-class). Capital letters are a habit, not a rule. All functions of the file can use them, and with `public const` other files too.

<!-- low -->

The type is always written. The length of an array can be the name of a constant, as in `[i32; LIMIT]`.

<!-- all -->

Giving one another value is an error:

<!-- high -->

```isimud error
const LIMIT = 3
LIMIT = 4
```

```output
error: `LIMIT` is a constant
 --> main.imud:2:1
  |
2 | LIMIT = 4
  | ^^^^^
  = help: it never changes, and no variable can have its name
```

<!-- medium -->

```isimud error
levelDefine: medium

const LIMIT = 3

fn main() {
    LIMIT = 4
}
```

```output
error: `LIMIT` is a constant
 --> main.imud:6:5
  |
6 |     LIMIT = 4
  |     ^^^^^
  = help: it never changes, and no variable can have its name
```

<!-- low -->

```isimud error
levelDefine: low

const LIMIT: i32 = 3

fn main() {
    LIMIT = 4
}
```

```output
error: `LIMIT` is a constant
 --> main.imud:6:5
  |
6 |     LIMIT = 4
  |     ^^^^^
  = help: it never changes, and no variable can have its name
```

<!-- all -->

## Functions that run while compiling

A function with `const` before `fn` can give the value of a constant. The compiler runs it, and the program has only the result:

<!-- high -->

```isimud
const PRIMES = primes(30)

const fn primes(limit: int) -> list[int]:
    found: list[int] = []
    for n in 2..limit:
        for other in found:
            if n % other == 0:
                break
        else:
            found.append(n)
    return found

println(PRIMES)
println(primes(10))
```

```output
[2, 3, 5, 7, 11, 13, 17, 19, 23, 29]
[2, 3, 5, 7]
```

<!-- medium -->

```isimud
levelDefine: medium

const PRIMES = primes(30)

const fn list[int] primes(limit: int) {
    var found: list[int] = []
    for n in 2..limit {
        var is_prime = true
        for other in found {
            if n % other == 0 { is_prime = false }
        }
        if is_prime { found.append(n) }
    }
    return found
}

fn main() {
    println(PRIMES)
    println(primes(10))
}
```

```output
[2, 3, 5, 7, 11, 13, 17, 19, 23, 29]
[2, 3, 5, 7]
```

<!-- low -->

```isimud
levelDefine: low

const SQUARES: [i32; 5] = squares()

const fn [i32; 5] squares() {
    var found: [i32; 5] = [0; 5]
    for i in 0..5 {
        found[i] = i * i
    }
    return found
}

fn main() {
    println(SQUARES[4])
    let again: [i32; 5] = squares()
    println(again[3])
}
```

```output
16
9
```

<!-- all -->

It is still a function like any other, and can be called while the program runs.

A mistake in it is found before the program exists:

<!-- high -->

```isimud error
const fn middle(values: list[int]) -> int:
    return values[len(values) // 2]

const MIDDLE = middle([])
println(MIDDLE)
```

```output
error: index out of range
 --> main.imud:2:19
  |
2 |     return values[len(values) // 2]
  |                   ^^^^^^^^^^^^^^^^
  = help: this runs while compiling, to find the value of `MIDDLE`
```

<!-- medium -->

```isimud error
levelDefine: medium

const fn int middle(values: list[int]) {
    return values[len(values) / 2]
}

const MIDDLE = middle([])

fn main() {
    println(MIDDLE)
}
```

```output
error: index out of range
 --> main.imud:4:19
  |
4 |     return values[len(values) / 2]
  |                   ^^^^^^^^^^^^^^^
  = help: this runs while compiling, to find the value of `MIDDLE`
```

<!-- low -->

```isimud error
levelDefine: low

const SIZE: u8 = doubled(200)

const fn u8 doubled(n: u8) {
    return n * 2
}

fn main() {
    println(SIZE)
}
```

```output
error: integer overflow
 --> main.imud:6:12
  |
6 |     return n * 2
  |            ^^^^^
  = help: this runs while compiling, to find the value of `SIZE`
```

<!-- all -->

## What cannot run while compiling

The result must be the same on every computer and every day. So a `const fn` cannot write or read anything, look at the clock, or use variables outside functions, and it only calls other functions with `const`:

<!-- high -->

```isimud error
const fn greet(name: string):
    println("Hello, {name}")

greet("Ana")
```

```output
error: `println` cannot run while compiling
 --> main.imud:2:5
  |
2 |     println("Hello, {name}")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- medium -->

```isimud error
levelDefine: medium

const fn greet(count: int) {
    println("Hello, all {count}")
}

fn main() {
    greet(3)
}
```

```output
error: `println` cannot run while compiling
 --> main.imud:4:5
  |
4 |     println("Hello, all {count}")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- low -->

```isimud error
levelDefine: low

const fn greet(count: i32) {
    println(count)
}

fn main() {
    greet(3)
}
```

```output
error: `println` cannot run while compiling
 --> main.imud:4:5
  |
4 |     println(count)
  |     ^^^^^^^^^^^^^^
```

<!-- all -->

Objects of classes, `try`, and changing text to numbers do not work there yet either. The compiler says which part is in the way.

<!-- high medium -->

`min`, `max`, `sum`, `abs`, `sorted`, `reversed`, and some functions of `std.math` such as `gcd` and `factorial` can run while compiling.

<!-- all -->

A constant that takes more than 20 million steps is an error, so a loop without an end cannot stop the compiler.

## In `match` and `switch`

The name of a constant is a pattern:

<!-- high -->

```isimud
const SMALL = 10
const LARGE = 100

fn size(n: int):
    return match n:
        SMALL: "small"
        LARGE: "large"
        else: "other"

println(size(10), size(50))
```

```output
small other
```

<!-- medium -->

```isimud
levelDefine: medium

const SMALL = 10
const LARGE = 100

fn main() {
    for n in [10, 50] {
        switch n {
            case SMALL: println("small")
            case LARGE: println("large")
            default: println("other")
        }
    }
}
```

```output
small
other
```

<!-- low -->

```isimud
levelDefine: low

const SMALL: i32 = 10
const LARGE: i32 = 100

fn main() {
    let sizes: [i32; 2] = [10, 50]
    for n in sizes {
        switch n {
            case SMALL: println(1)
            case LARGE: println(2)
            default: println(0)
        }
    }
}
```

```output
1
0
```

