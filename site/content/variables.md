# Variables

<!-- high -->

The first assignment to a name creates a variable, and later ones change it:

<!-- medium -->

`var` declares a variable that can change, and `let` one that cannot:

<!-- low -->

`var` declares a variable that can change, and `let` one that cannot. Both have their type written:

<!-- high -->

```isimud
name = "Ana"
score = 10
score = score + 5
score *= 2
println("{name} has {score} points")
```

```output
Ana has 30 points
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let bonus = 5
    var score = 10
    score = score + bonus
    score *= 2
    println("Ana has {score} points")
}
```

```output
Ana has 30 points
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let bonus: i32 = 5
    var score: i32 = 10
    score = score + bonus
    score *= 2
    println("Ana has {score} points")
}
```

```output
Ana has 30 points
```

<!-- medium low -->

Use `let` unless the variable has to change. Changing one is an error:

<!-- medium -->

```isimud error
levelDefine: medium

fn main() {
    let score = 10
    score = 20
}
```

```output
error: `score` is declared with `let` and cannot change
 --> main.imud:5:5
  |
5 |     score = 20
  |     ^^^^^
  = help: declare it with `var` instead
```

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    let score: i32 = 10
    score = 20
}
```

```output
error: `score` is declared with `let` and cannot change
 --> main.imud:5:5
  |
5 |     score = 20
  |     ^^^^^
  = help: declare it with `var` instead
```

<!-- all -->

## The type stays

<!-- high -->

A variable keeps the type of its first value. Isimud is compiled, so a value of another type is an error before the program runs:

<!-- medium -->

The type comes from the first value and stays. A value of another type is an error before the program runs:

<!-- low -->

A variable only takes values of its type. Another one is an error before the program runs:

<!-- high -->

```isimud error
score = 10
score = "ten"
```

```output
error: expected `int`, found `string`
 --> main.imud:2:9
  |
2 | score = "ten"
  |         ^^^^^
```

<!-- medium -->

```isimud error
levelDefine: medium

fn main() {
    var score = 10
    score = "ten"
}
```

```output
error: expected `int`, found `string`
 --> main.imud:5:13
  |
5 |     score = "ten"
  |             ^^^^^
```

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    var score: i32 = 10
    score = "ten"
}
```

```output
error: expected `i32`, found `string`
 --> main.imud:5:13
  |
5 |     score = "ten"
  |             ^^^^^
```

Leaving the type out is an error too:

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    var score = 10
}
```

```output
error: variables need a type in low-level files
 --> main.imud:4:9
  |
4 |     var score = 10
  |         ^^^^^
  = help: write it, as in `score: i32`
```

<!-- all -->

## Types

<!-- high -->

The compiler works out the type from the value. You can also write it:

<!-- medium -->

The compiler works out the type from the value. You can also write it, which this level needs only for empty lists and maps:

<!-- low -->

A number written in the code takes the type of the variable:

<!-- high -->

```isimud
age: u8 = 42
height: float = 1.7
is_member: bool = true
city = "Curitiba"
println("{age}, {height}, {is_member}, {city}")
```

```output
42, 1.7, true, Curitiba
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let age: u8 = 42
    let height: float = 1.7
    let is_member = true
    println("{age}, {height}, {is_member}")
}
```

```output
42, 1.7, true
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let age: u8 = 42
    let height: f64 = 1.7
    let is_member: bool = true
    println("{age}, {height}, {is_member}")
}
```

```output
42, 1.7, true
```

<!-- high medium -->

| Type | Holds |
| --- | --- |
| `int`, `uint` | Whole numbers of 64 bits, with and without a sign |
| `i8` to `i128`, `u8` to `u128` | Whole numbers of a given size |
| `f32` | A number with a fraction, in half the memory |
| `float` | Numbers with a fraction, of 64 bits |
| `bool` | `true` or `false` |
| `char` | One [character](strings.md), as in `'a'` |
| `string` | [Text](strings.md) |

<!-- low -->

| Type | Holds |
| --- | --- |
| `i8`, `i16`, `i32`, `i64`, `i128` | Whole numbers of that many bits |
| `u8`, `u16`, `u32`, `u64`, `u128` | Whole numbers without a sign |
| `f32`, `f64` | Numbers with a fraction |
| `bool` | `true` or `false` |
| `char` | One [character](strings.md), as in `'a'` |
| `string` | [Text](strings.md), with `import std.string` |

<!-- all -->

You can add your own types with [structs](structs.md) and [enums](enums.md).

<!-- high -->

## A value on every path

A variable can be used once every path to that line has given it a value. After an `if` with an `else`, it does not matter which block ran:

```isimud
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

```isimud error
temperature = 18
if temperature < 20:
    advice = "take a coat"
println(advice)
```

```output
error: `advice` may have no value here
 --> main.imud:4:9
  |
4 | println(advice)
  |         ^^^^^^
  = help: give it a value before, so that every path to this line sets it
```

The same goes for a variable created inside a loop, as the loop may not run at all.

<!-- medium low -->

## Where a variable lives

A variable lives until the end of the block that declares it. To use a value after an `if`, declare the variable before it:

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let temperature = 18
    var hours = 1
    if temperature < 20 {
        hours = 3
    }
    println("Heat for {hours} hours")
}
```

```output
Heat for 3 hours
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let temperature: i32 = 18
    var hours: i32 = 1
    if temperature < 20 {
        hours = 3
    }
    println("Heat for {hours} hours")
}
```

```output
Heat for 3 hours
```

<!-- all -->

## Outside functions

<!-- high -->

A variable that gets its value outside functions is there for all functions of the file. They can read it and change what is in it. To give it another value, a function says `global` first; without that, the name is a variable of its own, which ends with the function:

```isimud
count = 0
names: list[string] = []

fn enter(name):
    global count
    count += 1
    names.append(name)

fn guess():
    count = 100
    return count

enter("Ana")
enter("Leo")
println(count, names)
println(guess(), count)
```

```output
2 ["Ana", "Leo"]
100 2
```

<!-- medium -->

A `let` or `var` outside functions is there for all functions of the file and lasts as long as the program. One inside a function ends with it, and can have the same name:

```isimud
levelDefine: medium

let limit = 2
var count = 0

fn enter() {
    count += 1
}

fn main() {
    let limit = 5
    for i in 0..limit {
        enter()
    }
    println(count)
    println(limit)
}
```

```output
5
5
```

<!-- low -->

A `let` or `var` outside functions is there for all functions of the file. Its value must be known while compiling, and using a `var` needs `unsafe`, as [Pointers](pointers.md#variables-outside-functions) explains:

```isimud
levelDefine: low

var count: i32 = 0

fn enter() {
    unsafe { count += 1 }
}

fn main() {
    enter()
    enter()
    unsafe { println(count) }
}
```

```output
2
```

<!-- high medium -->

The values are set from top to bottom before anything uses them. A call that would use one too early is an error. Other files cannot see these variables, but can call functions that use them.

<!-- all -->

## Inside functions

<!-- high -->

Functions do not see the variables of other functions. Pass what they need as [parameters](functions.md).

To declare variables that cannot change, use the [medium or low level](levels.md).

<!-- medium low -->

Functions do not see the variables of other functions. Pass what they need as [parameters](functions.md).
