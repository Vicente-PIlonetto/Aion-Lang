# Numbers

`int` is the usual type for whole numbers and `float` for numbers with a fraction. An `int` has 64 bits on every system.

```aion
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

`/` divides and always gives a `float`. `//` divides and rounds down to a whole number, and `%` gives the remainder. They work as in Python, so `-7 // 2` is `-4` and `-7 % 2` is `1`.

The [medium and low levels](levels.md) divide as Rust and C do: there, `/` between whole numbers cuts off the fraction.

## Overflow stops the program

A result that does not fit its type never wraps around. The program stops and names the line:

```aion panic
level: u8 = 254
level += 1
println(level)
level += 1
println(level)
```

```output
255
panic: integer overflow at main.aion:4:1
```

Dividing by a whole number that is zero stops the program too. Dividing by a `float` follows the IEEE 754 standard instead: it never stops, and `1.0 / 0.0` is infinity.

## Types do not mix by themselves

Both sides of an operator must have the same type. Only `/` takes any two numbers.

```aion error
items = 3
price = 2.5
println(items * price)
```

```output
error: operator `*` cannot be applied to `int` and `float`
 --> main.aion:3:9
  |
3 | println(items * price)
  |         ^^^^^^^^^^^^^
  = help: convert one side, as in `int(...)`
```

Convert one side by using the type like a function:

```aion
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

Converting to a whole number cuts off the fraction. If the value does not fit the new type, the program stops, as with overflow.

A text that holds a number can be converted too, such as what [someone types](std-io-high.md#read-line). If it does not hold one, that is an [error](errors.md) that `try` can handle:

```aion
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

Numbers written in the code adapt to what is around them, so `half: float = 1 / 2` is `0.5` and `items + 1` works for any whole number type.

## Other sizes

`i8`, `i16`, `i32`, `i64` and `i128` hold whole numbers of that many bits, and `u8` to `u128` those without a sign. `int` is `i64` by another name, and `uint` is `u64`.

`f32` takes half the memory of a `float` and keeps about 7 digits instead of 15. Dividing two of them gives an `f32`:

```aion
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

Multiplying and dividing 128-bit numbers takes several times longer than with 64 bits.

## Ways to write them

```aion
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

`_` separates digits and has no effect on the value.

## At the low level

Low-level files name the size of every number: `i32`, `i64` or `f64`, but not `int` or `float`. They convert with `x as u8` and `text.parse::<i32>()`. See the [syntax of the low level](syntax-low.md#numbers).
