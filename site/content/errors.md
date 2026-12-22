# Errors and panics

Three things can go wrong. The compiler finds mistakes before the program exists. While it runs, a function can report an error that its caller handles, such as a wrong password. A panic stops the program because of a mistake in it, such as an index that does not exist.

## Compiler errors

An error shows the place, the reason and, when the compiler knows one, a fix. The compiler reports several at once:

```aion error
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
 --> main.aion:5:10
  |
5 | player = Player(name: "Ana")
  |          ^^^^^^^^^^^^^^^^^^^

error: expected `int`, found `string`
 --> main.aion:7:9
  |
7 | lives = "three"
  |         ^^^^^^^

error: unknown name `live`
 --> main.aion:8:9
  |
8 | println(live)
  |         ^^^^
```

`aion check` reports the errors of a program without building it, which is quicker.

## Handle an error

`raise` ends a function with an error, such as a text. `try` runs a block, and `except` takes over if something in it fails:

```aion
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

- The error goes through every function on the way until a `try` handles it.
- `except:` without a name works when the text does not matter.
- `raise error` inside `except` passes the error on.
- What the block did before the error stays done.

An error that nothing handles stops the program, with exit code 101:

```aion panic
println("start")
open_door(3)

fn open_door(number: int):
    raise "door {number} is locked"
```

```output
start
unhandled error: door 3 is locked at main.aion:5:5
```

## Errors with a type

A text is enough to tell the user what happened. When the program has to react to each problem in its own way, raise a [struct](structs.md) or an [enum](enums.md), and write its name after `except`:

```aion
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

- The first `except` for the type of the error runs. If there is none, the error goes on to the next `try`.
- `except error` handles all the others, so it comes last. There the error is its text, such as `NotFound(path: "a.txt")`. `raise error` still passes on the original one.
- `except NotFound:` works when what the error holds does not matter.
- To handle several problems together, make them the variants of one enum and use `match`.

## Finish in any case

The block of `finally` runs however the `try` ends: without an error, with one, or by `return`, `break` or `continue`. Use it to undo or report something in any case:

```aion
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

- `except` can be left out. The error then goes on after `finally`.
- `return`, `break` and `continue` cannot leave a `finally`, since the error or result that waits would get lost.
- An error in the `finally` replaces the one that waits.
- A panic ends the program at once, without running it.

The medium and low levels write `finally { }`.

## Errors at the medium and low levels

There the words are `throw` and `catch`, and a function that can fail says so with `throws`:

```aion
levelDefine: medium

fn main() {
    try {
        println(half(10))
        println(half(7))
    } catch error {
        println("Sorry: {error}")
    }
}

fn half(n: int) -> int throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
5
Sorry: the number is odd
```

The text is fixed here. To put values in it, a file at these levels needs [`std.string`](std-string-medium.md).

The compiler points at each error that could be forgotten:

```aion error
levelDefine: medium

fn main() {
    println(half(7))
}

fn half(n: int) -> int throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}
```

```output
error: `half` can fail, but nothing handles its error
 --> main.aion:4:13
  |
4 |     println(half(7))
  |             ^^^^^^^
  = help: put it inside a `try`, or write `throws` before the `{` of this function
```

Errors with a type work the same way, as in `catch NotFound as error { }`. `throws` does not say which types there are, so a `try` that handles only some of them still needs a last `catch`, or `throws` in its function:

```aion
levelDefine: medium

struct Odd { number: int }

fn main() {
    try {
        println(half(7))
    } catch Odd as error {
        println("{error.number} is odd")
    } catch error {
        println(error)
    }
}

fn half(n: int) -> int throws {
    if n % 2 != 0 { throw Odd(number: n) }
    return n / 2
}
```

```output
7 is odd
```

A function that writes `throws` can call others that fail without a `try`, and passes their errors on. High-level functions do not write it, as the compiler finds out which ones can fail.

## Panics

A panic stops the program when going on would mean a wrong result:

```aion panic
println(average(10, 0))

fn average(total: int, count: int):
    return total / count
```

```output
panic: division by zero at main.aion:4:12
```

These cause a panic:

- a whole number that no longer fits its type
- dividing by a whole number that is zero, with `/`, `//` or `%`
- an index that is not in the list
- a conversion whose value does not fit, such as `u8(300 + n)`
- calls nested too deep for the stack

`try` does not handle a panic. Check first what could cause it, as in `if count == 0: raise "nothing to count"`.

Everything printed before the panic is still written. The message goes to standard error, and the program ends with exit code 101.
