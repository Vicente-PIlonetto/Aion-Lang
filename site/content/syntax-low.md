# Syntax of the low level

For code where the type of every value matters, such as systems code. It is close to Rust and C, and the same as the [medium](syntax-medium.md) level except that every variable has its type written, and that numbers name their size and convert as in Rust. It also has what the other levels do not: [pointers](pointers.md), [arrays and views](arrays.md), [functions of C](c-and-rust.md) and [programs without an operating system](kernels.md).

## A whole program

```isimud
levelDefine: low

fn main() {
    let final_grade: f64 = average(10, 8, 6);
    println("The final grade is {final_grade}");
}

fn f64 average(a: f64, b: f64, c: f64) {
    return (a + b + c) / 3;
}
```

```output
The final grade is 8.0
```

- Everything goes inside functions, and the program starts in `main`.
- `let` declares a variable that stays the same, and `var` one that can change. Both need a type.
- Parameters need a type and no `let`. They cannot change.
- The type of a result comes before the name of the function, as in C. Without it, the function returns nothing.
- Other files can use only what is `public`. Writing `private` is optional.
- `println` writes a value and ends the line, and `print` leaves it open. `{ }` inside a string shows a value.
- Printing a text needs nothing else. Other uses of strings need [`import std.string`](std-string-low.md).
- A `;` at the end of a line is optional.

## Variables

```isimud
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

```isimud error
levelDefine: low

fn main() {
    var count = 1
}
```

```output
error: variables need a type in low-level files
 --> main.imud:4:9
  |
4 |     var count = 1
  |         ^^^^^
  = help: write it, as in `count: i32`
```

## Numbers

The types are `i8`, `i16`, `i32`, `i64` and `i128`, the same with `u` for numbers without a sign, and `f32` and `f64` for numbers with a fraction. There is no `int` or `float` here. A whole number that nothing else decides is an `i32`.

`as` converts one number to another type, and `parse` reads a number from a text:

```isimud
levelDefine: low

fn main() {
    let total: i32 = 200;
    let small: u8 = total as u8;
    let half: f64 = total as f64 / 3.0;
    println("{small} {half}");
    try {
        println("42".parse::<i32>() + 1);
        println("abc".parse::<f64>());
    } catch error {
        println(error);
    }
}
```

```output
200 66.66666666666667
43
cannot convert "abc" to `f64`
```

Unlike in Rust, `as` stops the program if the value does not fit the new type, instead of changing it. A text that holds no number is an [error](errors.md) to handle.

## Conditions and loops

```isimud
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

## Constants and choices

```isimud
levelDefine: low

const LIMIT: i32 = square(3)

const fn i32 square(n: i32) {
    return n * n
}

fn main() {
    switch LIMIT {
        case 0: println("nothing")
        case 1..=8: println("little")
        default: println("enough")
    }

    var n: i32 = 0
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

Fields can also go on one line, with commas between them: `struct Point { x: i32, y: i32 }`.

## Classes, interfaces and types in brackets

```isimud
levelDefine: low

interface Shape { fn f64 area(self) }

class Square(Shape) {
    private side: f64
    fn init(self, side: f64) { self.side = side }
    fn f64 area(self) { return self.side * self.side }
    fn void grow(self, by: f64) { self.side += by }
}

fn T first[T](items: list[T]) { return items[0] }

fn main() {
    let square: Square = Square(2)
    square.grow(1)
    let sizes: list[i32] = [4, 5]
    println("{square.area()} {first(sizes)}")
}
```

```output
9.0 4
```

[Classes](classes.md), [Extend a class](inheritance.md), [Interfaces](interfaces.md) and [Types that take types](generics.md) explain them.

## Lists

```isimud
levelDefine: low

fn main() {
    var items: list[i32] = [1, 2];
    items.append(3);
    items[0] = 10;
    println(items.pop());
    items.insert(0, 7);
    items.sort();
    println("{items[1..]} {items.contains(7)}");
    for item in items { println(item); }
    let empty: list[i32] = [];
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

## Maps

```isimud
levelDefine: low

import std.string

fn main() {
    var ages: map[string, i32] = {"ana": 30};
    ages["bia"] = 25;
    ages["ana"] += 1;
    println("{ages} {len(ages)}");
    println("{ages.get("caio", 0)} {ages.contains("caio")}");
    for name in ages { println(name); }
    let empty: map[string, i32] = {};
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
levelDefine: low

fn main() {
    try {
        println(half(10));
        println(half(7));
    } catch error {
        println("Sorry: {error}");
    }
}

fn i32 half(n: i32) throws {
    if n % 2 != 0 { throw "the number is odd"; }
    return n / 2;
}
```

```output
5
Sorry: the number is odd
```

A function that can fail says so with `throws`. [Errors and panics](errors.md) explains them.

## Pointers

```isimud
levelDefine: low

fn void add(total: *i32, value: i32) {
    unsafe { *total += value; }
}

fn main() {
    var total: i32 = 40;
    defer println(0);
    add(&total, 2);
    println(total);
    let nothing: *i32 = null;
    println(nothing == null);
}
```

```output
42
true
0
```

`defer` runs a statement when its block ends. [Pointers](pointers.md) explains both.

## Arrays and views

`[T; n]` holds `n` values and `[]T` leads to any number of them. `b"text"` is a view of bytes:

```isimud
levelDefine: low

fn main() {
    var data: [u8; 4] = [0; 4];
    data[1] = 7;
    unsafe {
        let view: []u8 = data[1..3];
        view[1] = 8;
    }
    println(data);
    println(b"hi");
}
```

```output
[0, 7, 8, 0]
[104, 105]
```

[Arrays and views](arrays.md) explains them.

## Functions of C

A block `extern "C"` declares functions of C, and `extern "C" fn` makes one that C can call. `fn i32(i32)` is the type of a pointer to a function:

```isimud
levelDefine: low

extern "C" {
    fn i32 abs(x: i32);
}

extern "C" fn i32 twice(x: i32) { return x * 2; }

fn main() {
    let change: fn i32(i32) = &twice;
    unsafe {
        println(abs(-4));
        println(change(4));
    }
}
```

```output
4
8
```

[C and Rust](c-and-rust.md) explains them.

## Threads

```isimud
levelDefine: low

fn i32 double(n: i32) { return n * 2 }

fn main() throws {
    let task: Task[i32] = async double(21)
    let result: i32 = await task
    let total: Shared[i32] = Shared(0)
    lock n in total { n += result }
    println(total.get())

    let numbers: Channel[i32] = Channel()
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
| `-a`, `!a`, `~a`, `*p`, `&a` | Negative, not, all bits the other way, what a pointer points to, address |
| `a as i32` | Convert a number or a pointer |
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

`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` and `>>=` are statements, so they cannot be used inside an expression.

There is no `**` at this level. [`std.math`](std-math-low.md) has `pow`.

## Comments

A comment goes from `//` to the end of the line, or from `/*` to `*/`, which can contain others.
