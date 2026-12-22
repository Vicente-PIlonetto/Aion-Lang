# Functions

A function lists its parameters, here with their types. `return` gives its result:

```aion
println(area(6, 7))
greet("Ana")

fn area(width: int, height: int):
    return width * height

fn greet(name: string):
    println("Hello, {name}!")
```

```output
42
Hello, Ana!
```

The order of the functions in a file does not matter.

## The type of the result

The first `return` decides the type of the result, and the others must agree. You can also write it after `->`, which helps whoever reads the function and lets it return whole numbers as `float`:

```aion
println(half(0))
println(half(5))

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
println(sign(5))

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
println(digits(2026))

fn digits(n: int) -> int:
    count = 1
    while n >= 10:
        n //= 10
        count += 1
    return count
```

```output
4
```

## Parameters with a default

Give a parameter a default with `=`, and calls can leave it out:

```aion
fn greet(name: string, greeting: string = "Hello", times: int = 1):
    for i in 0..times:
        println("{greeting}, {name}!")

greet("Ana")
greet("Bia", "Hi", 2)
```

```output
Hello, Ana!
Hi, Bia!
Hi, Bia!
```

A default is a number, `true`, `false` or a string. The parameters with one come last. This works at all [levels](levels.md).

## Parameters without a type

Leave out the type of a parameter, and the function takes values of any type that its body can work with:

```aion
fn add(a, b):
    return a + b

println(add(1, 2))
println(add(0.5, 0.25))
println(add("ship", "yard"))
```

```output
3
0.75
shipyard
```

The types are still checked before the program runs. When a call does not fit, the error says what each parameter was:

```aion error
fn add(a, b):
    return a + b

println(add(1, "yard"))
```

```output
error: operator `+` cannot be applied to `int` and `string`
 --> main.aion:2:12
  |
2 |     return a + b
  |            ^^^^^
  = help: write the value inside a string, as in `"total: {value}"` (here `a` is `int` and `b` is `string`)
```

The compiler makes one version of the function for each combination of types it is called with, so leaving types out does not make a program slower.

## Recursion

A function can call itself. If it never stops, the program ends with a clear message instead of a crash:

```aion panic
println(endless(1))

fn endless(n: int) -> int:
    return endless(n) + 1
```

```output
panic: stack overflow in `endless` at main.aion:3:4
```
