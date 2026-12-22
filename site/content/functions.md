# Functions

A function lists its parameters with their types. `return` gives its result:

```aion
print(area(6, 7))
greet("Ana")

fn area(width: int, height: int):
    return width * height

fn greet(name: string):
    print("Hello, {name}!")
```

```output
42
Hello, Ana!
```

The order of the functions in a file does not matter.

## The type of the result

The first `return` decides the type of the result, and the others must agree. You can also write it after `->`, which helps whoever reads the function and lets it return whole numbers as `float`:

```aion
print(half(0))
print(half(5))

fn half(n: int) -> float:
    if n == 0: return 0
    return float(n) / 2
```

```output
0.0
2.5
```

A function without a `return` that gives a value returns nothing. If the type of every `return` depends on the function itself, it has to be written.

## Every path must return

A function with a result has to return one whichever way it runs. The compiler checks that:

```aion error
print(sign(5))

fn sign(n: int) -> int:
    if n > 0:
        return 1
    elif n < 0:
        return -1
```

```output
error: function `sign` can end without returning `int`
 --> main.aion:7:17
  |
7 |         return -1
  |                 ^
```

## Parameters are variables

A function can change its parameters. That never affects the caller, which keeps its own values:

```aion
print(digits(2026))

fn digits(n: int) -> int:
    count = 1
    while n >= 10:
        n /= 10
        count += 1
    return count
```

```output
4
```

## Recursion

A function can call itself. If it never stops, the program ends with a clear message instead of a crash:

```aion panic
print(endless(1))

fn endless(n: int) -> int:
    return endless(n) + 1
```

```output
panic: stack overflow in `endless` at main.aion:3:4
```
