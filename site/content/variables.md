# Variables

The first assignment to a name creates a variable, and later ones change it:

```aion
name = "Ana"
score = 10
score = score + 5
score *= 2
println("{name} has {score} points")
```

```output
Ana has 30 points
```

## The type stays

A variable keeps the type of its first value. AION is compiled, so a value of another type is an error before the program runs:

```aion error
score = 10
score = "ten"
```

```output
error: expected `int`, found `string`
 --> main.aion:2:9
  |
2 | score = "ten"
  |         ^^^^^
```

## Types

The compiler works out the type from the value. You can also write it:

```aion
age: u8 = 42
height: float = 1.7
is_member: bool = true
city = "Curitiba"
println("{age}, {height}, {is_member}, {city}")
```

```output
42, 1.7, true, Curitiba
```

| Type | Holds |
| --- | --- |
| `int`, `uint` | Whole numbers of 64 bits, with and without a sign |
| `i8` to `i128`, `u8` to `u128` | Whole numbers of a given size |
| `f32` | A number with a fraction, in half the memory |
| `float` | Numbers with a fraction, of 64 bits |
| `bool` | `true` or `false` |
| `string` | Text |

You can add your own types with [structs](structs.md) and [enums](enums.md).

## A value on every path

A variable can be used once every path to that line has given it a value. After an `if` with an `else`, it does not matter which block ran:

```aion
temperature = 18
if temperature < 20:
    advice = "take a coat"
else:
    advice = "enjoy the sun"
println(advice)
```

```output
take a coat
```

Without the `else`, there is a path with no value, and the compiler says so:

```aion error
temperature = 18
if temperature < 20:
    advice = "take a coat"
println(advice)
```

```output
error: `advice` may have no value here
 --> main.aion:4:9
  |
4 | println(advice)
  |         ^^^^^^
  = help: give it a value before, so that every path to this line sets it
```

The same goes for a variable created inside a loop, as the loop may not run at all.

## Inside functions

Functions do not see the variables outside them. Pass what they need as [parameters](functions.md).

To declare variables that cannot change, use the [medium or low level](levels.md).
