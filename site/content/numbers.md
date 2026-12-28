# Numbers

<!-- high medium -->

`int` is the usual type for whole numbers and `float` for numbers with a fraction. An `int` has 64 bits on every system.

<!-- low -->

Every type of number says its size: `i8`, `i16`, `i32`, `i64` and `i128` for whole numbers, the same with `u` for those without a sign, and `f32` and `f64` for numbers with a fraction. A whole number that nothing else decides is an `i32`.

<!-- high -->

```isimud
println(7 + 3 * 2)
println(7 / 2)
println(7 // 2)
println(7 % 2)
println((7 + 3) * 2)
```

```output
13
3.5
3
1
20
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println(7 + 3 * 2)
    println(7 / 2)
    println(7.0 / 2)
    println(7 % 2)
    println(-7 / 2)
}
```

```output
13
3
3.5
1
-3
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println(7 + 3 * 2)
    println(7 / 2)
    println(7.0 / 2)
    println(7 % 2)
    println(-7 / 2)
}
```

```output
13
3
3.5
1
-3
```

<!-- high -->

`/` divides and always gives a `float`. `//` divides and rounds down to a whole number, and `%` gives the remainder. They work as in Python, so `-7 // 2` is `-4` and `-7 % 2` is `1`.

<!-- medium low -->

`/` between whole numbers cuts off the fraction, and `%` gives the remainder, with the sign of the left side. They work as in Rust and C, so `-7 % 2` is `-1`. Use numbers with a fraction to keep it.

<!-- all -->

## Overflow stops the program

A result that does not fit its type never wraps around. The program stops and names the line:

<!-- high -->

```isimud panic
level: u8 = 254
level += 1
println(level)
level += 1
println(level)
```

```output
255
panic: integer overflow at main.imud:4:1
```

<!-- medium -->

```isimud panic
levelDefine: medium

fn main() {
    var level: u8 = 254
    level += 1
    println(level)
    level += 1
    println(level)
}
```

```output
255
panic: integer overflow at main.imud:7:5
```

<!-- low -->

```isimud panic
levelDefine: low

fn main() {
    var level: u8 = 254
    level += 1
    println(level)
    level += 1
    println(level)
}
```

```output
255
panic: integer overflow at main.imud:7:5
```

<!-- high -->

Dividing by a whole number that is zero stops the program too. Dividing by a `float` follows the IEEE 754 standard instead: it never stops, and `1.0 / 0.0` is infinity.

<!-- medium low -->

Dividing by a whole number that is zero stops the program too. Dividing by a number with a fraction follows the IEEE 754 standard instead: it never stops, and `1.0 / 0.0` is infinity.

<!-- all -->

## Types do not mix by themselves

<!-- high -->

Whole numbers and fractions mix. The result has a fraction:

<!-- medium low -->

Both sides of an operator must have the same type.

<!-- high -->

```isimud
items = 3
price = 2.5
println(items * price)
```

```output
7.5
```

<!-- medium -->

```isimud error
levelDefine: medium

fn main() {
    let items = 3
    let price = 2.5
    println(items * price)
}
```

```output
error: operator `*` cannot be applied to `int` and `float`
 --> main.imud:6:13
  |
6 |     println(items * price)
  |             ^^^^^^^^^^^^^
  = help: convert one side, as in `int(...)`
```

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    let items: i32 = 3
    let price: f64 = 2.5
    println(items * price)
}
```

```output
error: operator `*` cannot be applied to `i32` and `f64`
 --> main.imud:6:13
  |
6 |     println(items * price)
  |             ^^^^^^^^^^^^^
  = help: convert one side, as in `x as i32`
```

<!-- high -->

Convert a value by using the type like a function:

<!-- medium -->

Convert one side by using the type like a function:

<!-- low -->

Convert one side with `as`:

<!-- high -->

```isimud
items = 3
price = 2.5
println(float(items) * price)
println(int(7.9))
println(u8(200))
```

```output
7.5
7
200
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let items = 3
    let price = 2.5
    println(float(items) * price)
    println(int(7.9))
    println(u8(200))
}
```

```output
7.5
7
200
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let items: i32 = 3
    let price: f64 = 2.5
    println(items as f64 * price)
    println(7.9 as i32)
    println(200 as u8)
}
```

```output
7.5
7
200
```

<!-- high medium -->

Converting to a whole number cuts off the fraction. If the value does not fit the new type, the program stops, as with overflow.

<!-- low -->

Converting to a whole number cuts off the fraction. If the value does not fit the new type, the program stops, as with overflow. In Rust and C, it would change instead.

<!-- high medium -->

A text that holds a number can be converted too, such as what [someone types](std-io.md#read-line). If it does not hold one, that is an [error](errors.md) that `try` can handle:

<!-- low -->

`parse` reads a number from a text, such as what [someone types](std-io.md#read-line). If the text does not hold one, that is an [error](errors.md) that `try` can handle:

<!-- high -->

```isimud
for text in ["42", "forty-two"]:
    try:
        println(int(text) + 1)
    except error:
        println(error)
```

```output
43
cannot convert "forty-two" to `int`
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    for text in ["42", "forty-two"] {
        try {
            println(int(text) + 1)
        } catch error {
            println(error)
        }
    }
}
```

```output
43
cannot convert "forty-two" to `int`
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    for text in ["42", "forty-two"] {
        try {
            println(text.parse::<i32>() + 1)
        } catch error {
            println(error)
        }
    }
}
```

```output
43
cannot convert "forty-two" to `i32`
```

<!-- high -->

Numbers written in the code adapt to what is around them, so `half: float = 1 / 2` is `0.5` and `items + 1` works for any whole number type.

<!-- medium -->

Numbers written in the code adapt to what is around them, so `let half: float = 1` works and `items + 1` does for any whole number type.

<!-- low -->

Numbers written in the code adapt to what is around them, so `let half: f64 = 1` works and `items + 1` does for any whole number type.

<!-- all -->

## Exact decimals

A `float` cannot hold most fractions exactly, so small errors add up. A `decimal` keeps the digits as you write them, which is what prices need:

<!-- high -->

```isimud
println(0.1 + 0.2)

price: decimal = 19.90
println(price * 3)
println(price / 4)
println(round(price * 0.175, 2))
println(price + 0.1 == 20)
```

```output
0.30000000000000004
59.70
4.975
3.48
true
```

<!-- medium -->

```isimud
levelDefine: medium

import std.math

fn main() {
    println(0.1 + 0.2)

    let price: decimal = 19.90
    println(price * 3)
    println(price / 4)
    println(math.round_to(price * 0.175, 2))
    println(price + 0.1 == 20)
}
```

```output
0.30000000000000004
59.70
4.975
3.48
true
```

<!-- low -->

```isimud
levelDefine: low

import std.math

fn main() {
    println(0.1 + 0.2)

    let price: decimal = 19.90
    println(price * 3)
    println(price / 4)
    println(math.round_to(price * 0.175, 2))
    println(price + 0.1 == 20)
}
```

```output
0.30000000000000004
59.70
4.975
3.48
true
```

<!-- all -->

- It holds up to 38 digits, with up to 38 of them after the point. `1.50` and `1.5` are equal, but each is written as it was given.
- `+`, `-` and `*` are exact while the result has room. Digits after the point that do not fit are rounded, as the endless ones of `1 / 3` are. A result too large before the point stops the program.
- Halves are rounded to the even neighbor, so `2.665` with two places is `2.66`.
- It takes 24 bytes, and calculating with it is slower than with a `float`.

<!-- high -->

Whole numbers mix with it. A `float` does not, since it is not exact: write `decimal(x)` to take the digits that it is shown with, or `float(price)` to go the other way. `decimal("19.90")` reads text.

<!-- medium -->

A `float` does not mix with it, since it is not exact: write `decimal(x)` to take the digits that it is shown with, or `float(price)` to go the other way. `decimal("19.90")` reads text, and `decimal(n)` takes a whole number.

<!-- low -->

An `f64` does not mix with it, since it is not exact: write `x as decimal` to take the digits that it is shown with, or `price as f64` to go the other way. `text.parse::<decimal>()` reads text.

<!-- all -->

A `decimal` cannot be the key of a map, and `**` does not take one. A `const` can hold one, but not calculate with it.

## Other sizes

<!-- high medium -->

`i8`, `i16`, `i32`, `i64` and `i128` hold whole numbers of that many bits, and `u8` to `u128` those without a sign. `int` is `i64` by another name, and `uint` is `u64`.

`f32` takes half the memory of a `float` and keeps about 7 digits instead of 15. Dividing two of them gives an `f32`:

<!-- low -->

| Type | Smallest | Largest |
| --- | --- | --- |
| `i8` | -128 | 127 |
| `i16` | -32,768 | 32,767 |
| `i32` | -2,147,483,648 | 2,147,483,647 |
| `i64` | About -9.2 × 10¹⁸ | About 9.2 × 10¹⁸ |
| `i128` | About -1.7 × 10³⁸ | About 1.7 × 10³⁸ |
| `u8` | 0 | 255 |
| `u16` | 0 | 65,535 |
| `u32` | 0 | 4,294,967,295 |
| `u64` | 0 | About 1.8 × 10¹⁹ |
| `u128` | 0 | About 3.4 × 10³⁸ |

`f32` takes half the memory of an `f64` and keeps about 7 digits instead of 15:

<!-- high -->

```isimud
println(u128(340282366920938463463374607431768211455))
third: f32 = 1.0
third /= 3
println(third)
println(1.0 / 3)
```

```output
340282366920938463463374607431768211455
0.33333334
0.3333333333333333
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println(u128(340282366920938463463374607431768211455))
    var third: f32 = 1.0
    third /= 3
    println(third)
    println(1.0 / 3)
}
```

```output
340282366920938463463374607431768211455
0.33333334
0.3333333333333333
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println(340282366920938463463374607431768211455 as u128)
    var third: f32 = 1.0
    third /= 3
    println(third)
    println(1.0 / 3)
}
```

```output
340282366920938463463374607431768211455
0.33333334
0.3333333333333333
```

<!-- all -->

Multiplying and dividing 128-bit numbers takes several times longer than with 64 bits.

<!-- low -->

High and medium files call `i64` and `f64` by the names `int` and `float`. They are the same types, so values pass between files without converting.

<!-- all -->

## Ways to write them

<!-- high -->

```isimud
println(1_000_000)
println(0xff)
println(0b1010)
println(0o755)
println(1.5e3)
```

```output
1000000
255
10
493
1500.0
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println(1_000_000)
    println(0xff)
    println(0b1010)
    println(0o755)
    println(1.5e3)
}
```

```output
1000000
255
10
493
1500.0
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println(1_000_000)
    println(0xff)
    println(0b1010)
    println(0o755)
    println(1.5e3)
}
```

```output
1000000
255
10
493
1500.0
```

<!-- all -->

`_` separates digits and has no effect on the value.

<!-- all -->

## Bits

These operators work on the bits of whole numbers: `&` keeps those that both have, `|` those that one of them has, and `^` those that only one has. `~` turns all around, and `<<` and `>>` move them:

<!-- high -->

```isimud
flags = 0b0101
println(flags & 0b0100)
println(flags | 0b0010)
println(flags ^ 0b0001)
println(1 << 4, 200 >> 3)
```

```output
4
7
4
16 25
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let flags = 0b0101
    println(flags & 0b0100)
    println(flags | 0b0010)
    println(flags ^ 0b0001)
    println("{1 << 4} {200 >> 3}")
}
```

```output
4
7
4
16 25
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let flags: u8 = 0b0101
    println(flags & 0b0100)
    println(flags | 0b0010)
    println(flags ^ 0b0001)
    let ones: u8 = ~0
    println("{1 << 4} {ones >> 3}")
}
```

```output
4
7
4
16 31
```
