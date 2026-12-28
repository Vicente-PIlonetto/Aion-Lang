# Errors and panics

Three things can go wrong. The compiler finds mistakes before the program exists. While it runs, a function can report an error that its caller handles, such as a wrong password. A panic stops the program because of a mistake in it, such as an index that does not exist.

## Compiler errors

An error shows the place, the reason and, when the compiler knows one, a fix. The compiler reports several at once:

<!-- high -->

```isimud error
struct Player:
    name: string
    lives: int

player = Player(name: "Ana")
lives = 3
lives = "three"
println(live)
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:5:10
  |
5 | player = Player(name: "Ana")
  |          ^^^^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.imud:7:9
  |
7 | lives = "three"
  |         ^^^^^^^

error: unknown name `live`
 --> main.imud:8:9
  |
8 | println(live)
  |         ^^^^
```

<!-- medium -->

```isimud error
levelDefine: medium

struct Player { level: int, lives: int }

fn main() {
    let player = Player(level: 1)
    var lives = 3
    lives = "three"
    println(live)
}
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:6:18
  |
6 |     let player = Player(level: 1)
  |                  ^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.imud:8:13
  |
8 |     lives = "three"
  |             ^^^^^^^

error: unknown name `live`
 --> main.imud:9:13
  |
9 |     println(live)
  |             ^^^^
```

<!-- low -->

```isimud error
levelDefine: low

struct Player { level: i32, lives: i32 }

fn main() {
    let player: Player = Player(level: 1)
    var lives: i32 = 3
    lives = "three"
    println(live)
}
```

```output
error: field `lives` of `Player` has no value
 --> main.imud:6:26
  |
6 |     let player: Player = Player(level: 1)
  |                          ^^^^^^^^^^^^^^^^

error: expected `i32`, found `string`
 --> main.imud:8:13
  |
8 |     lives = "three"
  |             ^^^^^^^

error: unknown name `live`
 --> main.imud:9:13
  |
9 |     println(live)
  |             ^^^^
```

<!-- all -->

`isimud check` reports the errors of a program without building it, which is quicker.

## Handle an error

<!-- high -->

`raise` ends a function with an error, such as a text. `try` runs a block, and `except` takes over if something in it fails:

<!-- medium low -->

`throw` ends a function with an error, such as a text, and a function that can fail says so with `throws`. `try` runs a block, and `catch` takes over if something in it fails:

<!-- high -->

```isimud
for text in ["ana", ""]:
    try:
        println(greeting(text))
    except error:
        println("Sorry: {error}")

fn greeting(name: string):
    if name == "": raise "the name is empty"
    return "Hello, {name}!"
```

```output
Hello, ana!
Sorry: the name is empty
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    try {
        println(half(10))
        println(half(7))
    } catch error {
        println("Sorry: {error}")
    }
}

fn int half(n: int) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
5
Sorry: the number is odd
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    try {
        println(half(10))
        println(half(7))
    } catch error {
        println("Sorry: {error}")
    }
}

fn i32 half(n: i32) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
5
Sorry: the number is odd
```

<!-- high -->

- The error goes through every function on the way until a `try` handles it.
- `except:` without a name works when the text does not matter.
- `raise error` inside `except` passes the error on.

<!-- medium low -->

- A function with `throws` can call others that fail without a `try`, and passes their errors on.
- `catch { }` without a name works when the text does not matter.
- `throw error` inside `catch` passes the error on.
- The text is fixed here. To put values in it, a file needs [`std.string`](std-string.md).

<!-- all -->

- What the block did before the error stays done.

<!-- high -->

An error that nothing handles stops the program, with exit code 101:

```isimud panic
println("start")
open_door(3)

fn open_door(number: int):
    raise "door {number} is locked"
```

```output
start
unhandled error: door 3 is locked at main.imud:5:5
```

<!-- medium low -->

The compiler points at each error that could be forgotten:

<!-- medium -->

```isimud error
levelDefine: medium

fn main() {
    println(half(7))
}

fn int half(n: int) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
error: `half` can fail, but nothing handles its error
 --> main.imud:4:13
  |
4 |     println(half(7))
  |             ^^^^^^^
  = help: put it inside a `try`, or write `throws` before the `{` of this function
```

<!-- low -->

```isimud error
levelDefine: low

fn main() {
    println(half(7))
}

fn i32 half(n: i32) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
error: `half` can fail, but nothing handles its error
 --> main.imud:4:13
  |
4 |     println(half(7))
  |             ^^^^^^^
  = help: put it inside a `try`, or write `throws` before the `{` of this function
```

<!-- medium low -->

`main` can have `throws` too. An error that reaches its end stops the program, with exit code 101:

<!-- medium -->

```isimud panic
levelDefine: medium

fn main() throws {
    println("start")
    open_door(3)
}

fn open_door(number: int) throws {
    if number > 2 { throw "there is no such door" }
}
```

```output
start
unhandled error: there is no such door at main.imud:9:21
```

<!-- low -->

```isimud panic
levelDefine: low

fn main() throws {
    println("start")
    open_door(3)
}

fn open_door(number: i32) throws {
    if number > 2 { throw "there is no such door" }
}
```

```output
start
unhandled error: there is no such door at main.imud:9:21
```

<!-- all -->

## Errors with a type

<!-- high -->

A text is enough to tell the user what happened. When the program has to react to each problem in its own way, raise a [struct](structs.md) or an [enum](enums.md), and write its name after `except`:

<!-- medium low -->

A text is enough to tell the user what happened. When the program has to react to each problem in its own way, throw a [struct](structs.md) or an [enum](enums.md), and write its name after `catch`:

<!-- high -->

```isimud
struct NotFound:
    path: string

struct Locked:
    path: string
    owner: string

for path in ["a.txt", "b.txt", "c.txt"]:
    try:
        open_note(path)
    except NotFound as error:
        println("There is no {error.path}")
    except Locked as error:
        println("Ask {error.owner} to close {error.path}")
    except error:
        println("Something else: {error}")

fn open_note(path: string):
    if path == "a.txt": raise NotFound(path: path)
    if path == "b.txt": raise Locked(path: path, owner: "Bia")
    raise "the disk is full"
```

```output
There is no a.txt
Ask Bia to close b.txt
Something else: the disk is full
```

<!-- medium -->

```isimud
levelDefine: medium

struct TooSmall { least: int }
struct TooLarge { most: int }

fn main() {
    for size in [36, 60, 41] {
        try {
            order(size)
        } catch TooSmall as error {
            println("The smallest is {error.least}")
        } catch TooLarge as error {
            println("The largest is {error.most}")
        } catch error {
            println("Something else: {error}")
        }
    }
}

fn order(size: int) throws {
    if size < 38 { throw TooSmall(least: 38) }
    if size > 46 { throw TooLarge(most: 46) }
    throw "the store is closed"
}
```

```output
The smallest is 38
The largest is 46
Something else: the store is closed
```

<!-- low -->

```isimud
levelDefine: low

struct TooSmall { least: i32 }
struct TooLarge { most: i32 }

fn main() {
    for size in [36, 60, 41] {
        try {
            order(size)
        } catch TooSmall as error {
            println("The smallest is {error.least}")
        } catch TooLarge as error {
            println("The largest is {error.most}")
        } catch error {
            println("Something else: {error}")
        }
    }
}

fn order(size: i32) throws {
    if size < 38 { throw TooSmall(least: 38) }
    if size > 46 { throw TooLarge(most: 46) }
    throw "the store is closed"
}
```

```output
The smallest is 38
The largest is 46
Something else: the store is closed
```

<!-- high -->

- The first `except` for the type of the error runs. If there is none, the error goes on to the next `try`.
- `except error` handles all the others, so it comes last. There the error is its text, such as `NotFound(path: "a.txt")`. `raise error` still passes on the original one.
- `except NotFound:` works when what the error holds does not matter.

<!-- medium low -->

- The first `catch` for the type of the error runs. If there is none, the error goes on to the next `try`.
- `catch error` handles all the others, so it comes last. There the error is its text, such as `TooSmall(least: 38)`. `throw error` still passes on the original one.
- `throws` does not say which types there are. A `try` that handles only some of them needs that last `catch`, or `throws` in its function.
- `catch TooSmall { }` works when what the error holds does not matter.

<!-- all -->

- To handle several problems together, make them the variants of one enum and use `match`.

## Finish in any case

The block of `finally` runs however the `try` ends: without an error, with one, or by `return`, `break` or `continue`. Use it to undo or report something in any case:

<!-- high -->

```isimud
println(share(10, 2))
println(share(10, 0))

fn share(total: int, people: int):
    println("sharing {total}")
    try:
        if people == 0: raise "there is nobody"
        return "{total / people} each"
    except error:
        return "not possible: {error}"
    finally:
        println("done")
```

```output
sharing 10
done
5.0 each
sharing 10
done
not possible: there is nobody
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println(share(10, 2))
    println(share(10, 0))
}

fn int share(total: int, people: int) {
    println("sharing {total}")
    try {
        if people == 0 { throw "there is nobody" }
        return total / people
    } catch error {
        println("not possible: {error}")
        return 0
    } finally {
        println("done")
    }
}
```

```output
sharing 10
done
5
sharing 10
not possible: there is nobody
done
0
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println(share(10, 2))
    println(share(10, 0))
}

fn i32 share(total: i32, people: i32) {
    println("sharing {total}")
    try {
        if people == 0 { throw "there is nobody" }
        return total / people
    } catch error {
        println("not possible: {error}")
        return 0
    } finally {
        println("done")
    }
}
```

```output
sharing 10
done
5
sharing 10
not possible: there is nobody
done
0
```

<!-- high -->

- `except` can be left out. The error then goes on after `finally`.

<!-- medium low -->

- `catch` can be left out. The error then goes on after `finally`.

<!-- all -->

- `return`, `break` and `continue` cannot leave a `finally`, since the error or result that waits would get lost.
- An error in the `finally` replaces the one that waits.
- A panic ends the program at once, without running it.

## Panics

A panic stops the program when going on would mean a wrong result:

<!-- high -->

```isimud panic
println(average(10, 0))

fn average(total: int, count: int):
    return total / count
```

```output
panic: division by zero at main.imud:4:12
```

<!-- medium -->

```isimud panic
levelDefine: medium

fn main() {
    println(average(10, 0))
}

fn int average(total: int, count: int) {
    return total / count
}
```

```output
panic: division by zero at main.imud:8:12
```

<!-- low -->

```isimud panic
levelDefine: low

fn main() {
    println(average(10, 0))
}

fn i32 average(total: i32, count: i32) {
    return total / count
}
```

```output
panic: division by zero at main.imud:8:12
```

<!-- all -->

These cause a panic:

- a whole number that no longer fits its type

<!-- high -->

- dividing by a whole number that is zero, with `/`, `//` or `%`

<!-- medium low -->

- dividing by a whole number that is zero, with `/` or `%`

<!-- all -->

- an index that is not in the list

<!-- high medium -->

- a conversion whose value does not fit, such as `u8(300 + n)`

<!-- low -->

- a conversion whose value does not fit, such as `(300 + n) as u8`

<!-- all -->

- calls nested too deep for the stack

<!-- high -->

`try` does not handle a panic. Check first what could cause it, as in `if count == 0: raise "nothing to count"`.

<!-- medium low -->

`try` does not handle a panic. Check first what could cause it, as in `if count == 0 { throw "nothing to count" }`.

<!-- all -->

Everything printed before the panic is still written. The message goes to standard error, and the program ends with exit code 101.
