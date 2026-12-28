# Functions

<!-- high -->

A function lists its parameters, here with their types. `return` gives its result:

<!-- medium low -->

A function lists its parameters with their types. The type of the result comes before the name, as in C, and `return` gives it:

<!-- high -->

```isimud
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

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    println(area(6, 7))
    greet("Ana")
}

fn int area(width: int, height: int) {
    return width * height
}

fn greet(name: string) {
    println("Hello, {name}!")
}
```

```output
42
Hello, Ana!
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    println(area(6, 7))
    greet("Ana")
}

fn i32 area(width: i32, height: i32) {
    return width * height
}

fn greet(name: string) {
    println("Hello, {name}!")
}
```

```output
42
Hello, Ana!
```

<!-- all -->

The order of the functions in a file does not matter.

<!-- high -->

## The type of the result

The first `return` decides the type of the result, and the others must agree. You can also write it after `->`, which helps whoever reads the function and lets it return whole numbers as `float`:

```isimud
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

<!-- medium low -->

A function without a type returns nothing, as `greet` does.

<!-- all -->

## Every path must return

A function with a result has to return one whichever way it runs. The compiler checks that:

<!-- high -->

```isimud error
println(sign(5))

fn sign(n: int) -> int:
    if n > 0:
        return 1
    elif n < 0:
        return -1
```

```output
error: function `sign` can end without returning `int`
 --> main.imud:7:17
  |
7 |         return -1
  |                 ^
```

<!-- medium -->

```isimud error
levelDefine: medium

fn main() {
    println(sign(5))
}

fn int sign(n: int) {
    if n > 0 {
        return 1
    } else if n < 0 {
        return -1
    }
}
```

```output
error: function `sign` can end without returning `int`
  --> main.imud:13:1
   |
13 | }
   | ^
```

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    println(sign(5))
}

fn i32 sign(n: i32) {
    if n > 0 {
        return 1
    } else if n < 0 {
        return -1
    }
}
```

```output
error: function `sign` can end without returning `i32`
  --> main.imud:13:1
   |
13 | }
   | ^
```

<!-- high -->

## Parameters are variables

A function can change its parameters. That never affects the caller, which keeps its own values:

```isimud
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

<!-- medium low -->

## Parameters stay the same

A parameter cannot change. Copy it into a `var` to work on it, which never affects the caller:

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println(digits(2026))
}

fn int digits(n: int) {
    var left = n
    var count = 1
    while left >= 10 {
        left /= 10
        count += 1
    }
    return count
}
```

```output
4
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println(digits(2026))
}

fn i32 digits(n: i32) {
    var left: i32 = n
    var count: i32 = 1
    while left >= 10 {
        left /= 10
        count += 1
    }
    return count
}
```

```output
4
```

<!-- all -->

## Parameters with a default

Give a parameter a default with `=`, and calls can leave it out:

<!-- high -->

```isimud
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

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    greet("Ana")
    greet("Bia", "Hi", 2)
}

fn greet(name: string, greeting: string = "Hello", times: int = 1) {
    for i in 0..times {
        println("{greeting}, {name}!")
    }
}
```

```output
Hello, Ana!
Hi, Bia!
Hi, Bia!
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    greet("Ana")
    greet("Bia", "Hi", 2)
}

fn greet(name: string, greeting: string = "Hello", times: i32 = 1) {
    for i in 0..times {
        println("{greeting}, {name}!")
    }
}
```

```output
Hello, Ana!
Hi, Bia!
Hi, Bia!
```

<!-- all -->

A default is a number, `true`, `false`, a string, or a list or map of these, such as `[]`. The parameters with one come last.

## Arguments with names

An argument can have the name of its parameter. This tells what a value is for, and reaches a parameter without the ones before it:

<!-- high -->

```isimud
fn greet(name: string, greeting: string = "Hello", loud: bool = false):
    end = "!" if loud else "."
    println("{greeting}, {name}{end}")

greet("Ana", loud: true)
greet(name: "Bia", greeting: "Hi")
```

```output
Hello, Ana!
Hi, Bia.
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    greet("Ana", loud: true)
    greet(name: "Bia", greeting: "Hi")
}

fn greet(name: string, greeting: string = "Hello", loud: bool = false) {
    let end = "!" if loud else "."
    println("{greeting}, {name}{end}")
}
```

```output
Hello, Ana!
Hi, Bia.
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    greet("Ana", loud: true)
    greet(name: "Bia", greeting: "Hi")
}

fn greet(name: string, greeting: string = "Hello", loud: bool = false) {
    let end: string = "!" if loud else "."
    println("{greeting}, {name}{end}")
}
```

```output
Hello, Ana!
Hi, Bia.
```

<!-- all -->

Names work for functions, methods and the `init` of a class. They come after the arguments without one, and in the order of the parameters, since arguments run in the order in which they are written.

<!-- high -->

## Parameters without a type

Leave out the type of a parameter, and the function takes values of any type that its body can work with:

```isimud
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

```isimud error
fn add(a, b):
    return a + b

println(add(1, "yard"))
```

```output
error: operator `+` cannot be applied to `int` and `string`
 --> main.imud:2:12
  |
2 |     return a + b
  |            ^^^^^
  = help: write the value inside a string, as in `"total: {value}"` (here `a` is `int` and `b` is `string`)
```

The compiler makes one version of the function for each combination of types it is called with, so leaving types out does not make a program slower.

<!-- high medium -->

## Functions as values

A function can be given to another one, or kept in a variable or an object. `fn int(int)` is the type of one that takes an `int` and gives another, and `fn(string)` that of one that gives nothing.

<!-- high -->

A function without a name has its parameters and one expression, one assignment to a field of an object, as in `fn(text): person.name = text`, or one `append`, as in `fn(text): names.append(text)`. If its place tells the types of the parameters, leave them out:

```isimud
fn twice(change: fn int(int), n: int) -> int:
    return change(change(n))

fn double(n: int) -> int:
    return n * 2

step = 10
println(twice(fn(n): n + step, 1))
println(twice(double, 1))
```

```output
21
4
```

For more than an expression, give the function a name and pass that name. This is how an object keeps what to do later:

```isimud
class Button:
    label: string
    action: fn()

class Counter:
    total: int = 0

counter = Counter()

fn add(to: Counter):
    to.total += 1

more = Button(label: "+1", action: fn(): add(counter))
more.action()
more.action()
println(counter.total)
```

```output
2
```

<!-- medium -->

A function without a name has its parameters and a block. If its place tells the types of the parameters, leave them out:

```isimud
levelDefine: medium

fn main() {
    let step = 10
    println(twice(fn(n) { return n + step }, 1))
    println(twice(double, 1))
}

fn int twice(change: fn int(int), n: int) {
    return change(change(n))
}

fn int double(n: int) {
    return n * 2
}
```

```output
21
4
```

The type of the result is that of its first `return`.

<!-- high medium -->

It has a copy of each variable it uses, made where it is written. Changing the variable later does not change the copy, and the function cannot change it either. An object is not copied, so what the function changes in one is seen everywhere. Functions cannot be compared or printed.

<!-- low -->

## Functions as values

A function without a name, such as `fn(n: i32) { return n + 1 }`, can be given to functions of files at the other levels, and to [`sort`](lists.md). It has copies of the variables it uses. In low-level files, `fn i32(i32)` is the type of a pointer to a function of [C](c-and-rust.md), which has no copies.

<!-- all -->

## Public and private

A function is private: only its own file can use it. Put `public` before it to use it in [other files](modules.md), as in `public fn`. Writing `private fn` is the same as leaving it out, and says that it is on purpose. Structs, enums and the fields of structs work the same way.

## Recursion

A function can call itself. If it never stops, the program ends with a clear message instead of a crash:

<!-- high -->

```isimud panic
println(endless(1))

fn endless(n: int) -> int:
    return endless(n) + 1
```

```output
panic: stack overflow in `endless` at main.imud:3:4
```

<!-- medium -->

```isimud panic
levelDefine: medium

fn main() {
    println(endless(1))
}

fn int endless(n: int) {
    return endless(n) + 1
}
```

```output
panic: stack overflow in `endless` at main.imud:7:8
```

<!-- low -->

```isimud panic
levelDefine: low

fn main() {
    println(endless(1))
}

fn i32 endless(n: i32) {
    return endless(n) + 1
}
```

```output
panic: stack overflow in `endless` at main.imud:7:8
```
