# Syntax of the medium level

For programs that should say what can change and where each block ends. Types can still be left out of variables. Compare it with the [high](syntax-high.md) and [low](syntax-low.md) levels.

## A whole program

```isimud
levelDefine: medium

fn main() {
    let final_grade = average(10, 8, 6);
    println("The final grade is {final_grade}");
}

fn float average(a: float, b: float, c: float) {
    return (a + b + c) / 3;
}
```

```output
The final grade is 8.0
```

- Everything goes inside functions, and the program starts in `main`.
- `let` declares a variable that stays the same, and `var` one that can change. The type is found from the value.
- Parameters need a type and no `let`. They cannot change.
- The type of a result comes before the name of the function, as in C. Without it, the function returns nothing.
- Other files can use only what is `public`. Writing `private` is optional.
- `println` writes a value and ends the line, and `print` leaves it open. `{ }` inside a string shows a value.
- Printing a text needs nothing else. Other uses of strings need [`import std.string`](std-string-medium.md).
- A `;` at the end of a line is optional.

## Variables

```isimud
levelDefine: medium

fn main() {
    let fixed = 1
    var count = fixed
    count += 1
    let small: u8 = 200
    println("{count} {small}")
}
```

```output
2 200
```

## Conditions and loops

```isimud
levelDefine: medium

fn main() {
    for n in 1..=4 {
        if n == 1 {
            println("one")
        } else if n == 2 || n == 3 {
            println("some")
        } else {
            println("many")
        }
    }

    var left = 2
    while left > 0 {
        left -= 1
    }

    loop {
        left += 1
        if !(left < 3) { break }
    }
    println(left)
}
```

```output
one
some
some
many
3
```

`1..=4` includes the 4, and `1..4` does not. `continue` goes on with the next round.

## Constants and choices

```isimud
levelDefine: medium

const LIMIT = square(3)

const fn int square(n: int) {
    return n * n
}

fn main() {
    switch LIMIT {
        case 0: println("nothing")
        case 1..=8: println("little")
        default: println("enough")
    }

    var n = 0
    do {
        n += 1
    } while n < 5
    println(n)

    search: for a in 1..10 {
        for b in 1..10 {
            if a * b == 42 {
                println("{a} {b}")
                break search
            }
        }
    }
}
```

```output
enough
5
6 7
```

The value of a [constant](constants.md) is found while compiling. A `case` never goes on with the next one.

## Your own types

```isimud
levelDefine: medium

struct Point {
    x: int
    y: int
}

enum Move {
    Stay
    By(offset: Point)
}

fn main() {
    let p = apply(Point(x: 1, y: 2), Move.By(Point(x: 3, y: 4)))
    println("{p.x} {p.y}")
}

fn Point apply(p: Point, move_by: Move) {
    match move_by {
        Stay => return p
        By(offset) => return add(p, offset)
    }
}

fn Point add(a: Point, b: Point) {
    return Point(x: a.x + b.x, y: a.y + b.y)
}
```

```output
4 6
```

Fields can also go on one line, with commas between them: `struct Point { x: int, y: int }`.

## Classes, interfaces and types in brackets

```isimud
levelDefine: medium
import std.string

interface Shape { fn float area(self) }

class Square(Shape) {
    private side: float
    fn init(self, side: float) { self.side = side }
    fn float area(self) { return self.side * self.side }
    fn void grow(self, by: float) { self.side += by }
}

fn T first[T](items: list[T]) { return items[0] }

fn main() {
    let square = Square(2)
    square.grow(1)
    println("{square.area()} {first(["a", "b"])}")
}
```

```output
9.0 a
```

[Classes](classes.md), [Extend a class](inheritance.md), [Interfaces](interfaces.md) and [Types that take types](generics.md) explain them.

## Lists

```isimud
levelDefine: medium

fn main() {
    var items = [1, 2]
    items.append(3)
    items[0] = 10
    println(items.pop())
    items.insert(0, 7)
    items.sort()
    println("{items[1..]} {items.contains(7)}")
    for item in items { println(item) }
    let empty: list[int] = []
    println(len(empty))
}
```

```output
3
[7, 10] true
2
7
10
0
```

## Maps

```isimud
levelDefine: medium

import std.string

fn main() {
    var ages = {"ana": 30}
    ages["bia"] = 25
    ages["ana"] += 1
    println("{ages} {len(ages)}")
    println("{ages.get("caio", 0)} {ages.contains("caio")}")
    for name in ages { println(name) }
    let empty: map[string, int] = {}
}
```

```output
{"ana": 31, "bia": 25} 2
0 false
ana
bia
```

## Errors

```isimud
levelDefine: medium

fn main() {
    try {
        println(half(10))
        println(half(7))
    } catch error {
        println("Sorry: {error}")
    }
}

fn int half(n: int) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
5
Sorry: the number is odd
```

A function that can fail says so with `throws`. [Errors and panics](errors.md) explains them.

## Threads

```isimud
levelDefine: medium

fn int double(n: int) { return n * 2 }

fn main() throws {
    let task = async double(21)
    let result = await task
    let total = Shared(0)
    lock n in total { n += result }
    println(total.get())

    let numbers = Channel[int]()
    numbers.send(1)
    numbers.close()
    for n in numbers { println(n) }
}
```

```output
42
1
```

`async` runs a call in another thread, and `await` gives its result or its error. [Threads](threads.md) says more.

## Operators

From the one that binds tightest to the loosest:

| Operators | Meaning |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Field, element, call |
| `a ** b` | Power, from right to left: `2 ** 3 ** 2` is `2 ** 9` |
| `-a`, `!a`, `~a` | Negative, not, all bits the other way |
| `*`, `/`, `%` | Multiply, divide, remainder. Between whole numbers, `/` cuts off the fraction |
| `+`, `-` | Add, or join strings with `std.string`, subtract |
| `<<`, `>>` | Move the bits to the left or to the right |
| `&` | Bits that both have |
| `^` | Bits that only one has |
| `\|` | Bits that at least one has |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compare numbers or strings. They cannot be chained |
| `&&` | And |
| `\|\|` | Or |
| `a if c else b` | `a` if `c` is true, otherwise `b` |

`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` and `>>=` are statements, so they cannot be used inside an expression. The power goes first, so `-2 ** 2` is `-4`.

## Comments

A comment goes from `//` to the end of the line, or from `/*` to `*/`, which can contain others.
