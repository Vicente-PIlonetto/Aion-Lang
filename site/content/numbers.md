# Numbers

`int` is the usual type for whole numbers and `float` for numbers with a fraction. An `int` has 64 bits on every system.

```aion body
print(7 + 3 * 2)
print(7 / 2)
print(7 % 2)
print(7.0 / 2.0)
print((7 + 3) * 2)
```

```output
13
3
1
3.5
20
```

Dividing whole numbers cuts off the fraction. `%` gives the remainder, with the sign of the left side.

## Overflow stops the program

A result that does not fit its type never wraps around. The program stops and names the line:

```aion panic
fn main() {
    var level: u8 = 254
    level += 1
    print(level)
    level += 1
    print(level)
}
```

```output
255
panic: integer overflow at main.aion:5:5
```

Dividing a whole number by zero stops the program too. A `float` follows the IEEE 754 standard instead: it never stops, and `1.0 / 0.0` is infinity.

## Types do not mix by themselves

Both sides of an operator must have the same type:

```aion error
fn main() {
    let items = 3
    let price = 2.5
    print(items * price)
}
```

```output
error: operator `*` cannot be applied to `int` and `float`
 --> main.aion:4:11
  |
4 |     print(items * price)
  |           ^^^^^^^^^^^^^
  = help: convert one side, as in `int(...)`
```

Convert one side by using the type like a function:

```aion body
let items = 3
let price = 2.5
print(float(items) * price)
print(int(7.9))
print(u8(200))
```

```output
7.5
7
200
```

Converting to a whole number cuts off the fraction. If the value does not fit the new type, the program stops, as with overflow.

Numbers written in the code adapt to what is around them, so `let half: float = 1 / 2` is `0.5` and `items + 1` works for any whole number type.

## Ways to write them

```aion body
print(1_000_000)
print(0xff)
print(0b1010)
print(0o755)
print(1.5e3)
```

```output
1000000
255
10
493
1500.0
```

`_` separates digits and has no effect on the value.
