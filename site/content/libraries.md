# Libraries

A library is a set of functions that a program can import. The standard library comes with the compiler, so there is nothing to install. Its modules start with `std`:

| Module | For | How to use it |
| --- | --- | --- |
| `std.io` | The keyboard, the screen and files | [High](std-io-high.md), [medium](std-io-medium.md), [low](std-io-low.md) |

Each library has one page for each [level](levels.md), with the examples written in the syntax of that level.

More modules will come. Libraries written by others need a package manager, which does not exist yet. Until then, a program can be split into [modules](modules.md) of its own.

## Use a library

`import` makes a module available under the last part of its name:

```aion
import std.io

io.write("Hello, ")
io.write("AION!\n")
```

```output
Hello, AION!
```

Name the functions to use them without the module:

```aion
import std.io.{write}

write("Hello!\n")
```

```output
Hello!
```

A file can use a library at any level, whatever the level of the library itself.

## Always there

These need no import:

| | |
| --- | --- |
| `print(value)` | Writes a value and ends the line |
| `len(list)` | How many elements a [list](lists.md) has |
| `list.append(value)` | Adds an element to the end of a list |
| `string(value)` | The [text](strings.md) of a value |
| `int(value)`, `u8(value)`, `float(value)` and the other [number types](numbers.md) | Converts a number, or a text that holds one |
