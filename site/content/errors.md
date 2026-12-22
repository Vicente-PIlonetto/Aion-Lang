# Errors and panics

AION has two kinds of trouble. An error is found by the compiler, before the program exists. A panic happens while the program runs.

## Compiler errors

An error shows the place, the reason and, when the compiler knows one, a fix. The compiler reports several at once:

```aion error
struct Player:
    name: string
    lives: int

player = Player(name: "Ana")
lives = 3
lives = "three"
print(live)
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
 --> main.aion:8:7
  |
8 | print(live)
  |       ^^^^
```

`aion check` reports the errors of a program without building it, which is quicker.

## Panics

A panic stops the program when going on would mean a wrong result:

```aion panic
print(average(10, 0))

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

Everything printed before the panic is still written. The message goes to standard error, and the program ends with exit code 101.

## Not there yet

A program cannot recover from a panic, and there is no way yet for a function to report a failure that its caller handles.
