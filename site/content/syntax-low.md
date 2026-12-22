# Syntax of the low level

For code where the type of every value matters, such as systems code. It is close to Rust and C, and the same as the [medium](syntax-medium.md) level except that every variable has its type written. Pointers and manual memory are planned for it and do not exist yet.

## A whole program

```aion
levelDefine: low

fn main() {
    let final_grade: float = average(10, 8, 6);
    println("The final grade is {final_grade}");
}

fn average(a: float, b: float, c: float) -> float {
    return (a + b + c) / 3;
}
```

```output
The final grade is 8.0
```

- Everything goes inside functions, and the program starts in `main`.
- `let` declares a variable that stays the same, and `var` one that can change. Both need a type.
- Parameters need a type and no `let`. They cannot change.
- The type of a result comes after `->`. Without it, the function returns nothing.
- `println` writes a value and ends the line, and `print` leaves it open. `{ }` inside a string shows a value.
- Printing a text needs nothing else. Other uses of strings need [`import std.string`](std-string-low.md).
- A `;` at the end of a line is optional.

## Variables

```aion
levelDefine: low

fn main() {
    let fixed: i32 = 1
    var count: i32 = fixed
    count += 1
    let small: u8 = 200
    println("{count} {small}")
}
```

```output
2 200
```

Leaving a type out is an error:

```aion error
levelDefine: low

fn main() {
    var count = 1
}
```

```output
error: variables need a type in low-level files
 --> main.aion:4:9
  |
4 |     var count = 1
  |         ^^^^^
  = help: write it, as in `count: int`
```

## Conditions and loops

```aion
levelDefine: low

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

    var left: i32 = 2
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

## Your own types

```aion
levelDefine: low

struct Point {
    x: i32
    y: i32
}

enum Move {
    Stay
    By(offset: Point)
}

fn main() {
    let p: Point = apply(Point(x: 1, y: 2), Move.By(Point(x: 3, y: 4)))
    println("{p.x} {p.y}")
}

fn apply(p: Point, move_by: Move) -> Point {
    match move_by {
        Stay => return p
        By(offset) => return add(p, offset)
    }
}

fn add(a: Point, b: Point) -> Point {
    return Point(x: a.x + b.x, y: a.y + b.y)
}
```

```output
4 6
```

Fields can also go on one line, with commas between them: `struct Point { x: i32, y: i32 }`.

## Lists

```aion
levelDefine: low

fn main() {
    var items: list[int] = [1, 2];
    items.append(3);
    items[0] = 10;
    println(items.pop());
    items.insert(0, 7);
    items.sort();
    println("{items[1..]} {items.contains(7)}");
    for item in items { println(item); }
    let empty: list[int] = [];
    println(len(empty));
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

## Errors

```aion
levelDefine: low

fn main() {
    try {
        println(half(10));
        println(half(7));
    } catch error {
        println("Sorry: {error}");
    }
}

fn half(n: int) -> int throws {
    if n % 2 != 0 { throw "the number is odd"; }
    return n / 2;
}
```

```output
5
Sorry: the number is odd
```

A function that can fail says so with `throws`. [Errors and panics](errors.md) explains them.

## Operators

From the one that binds tightest to the loosest:

| Operators | Meaning |
| --- | --- |
| `a.b`, `a[i]`, `f(x)` | Field, element, call |
| `-a`, `!a` | Negative, not |
| `*`, `/`, `%` | Multiply, divide, remainder. Between whole numbers, `/` cuts off the fraction |
| `+`, `-` | Add, or join strings with `std.string`, subtract |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Compare. They cannot be chained |
| `&&` | And |
| `\|\|` | Or |

`=`, `+=`, `-=`, `*=`, `/=` and `%=` are statements, so they cannot be used inside an expression.

## Comments

A comment goes from `//` to the end of the line, or from `/*` to `*/`, which can contain others.
