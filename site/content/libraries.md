# Libraries

A library is a set of functions that a program can import. The standard library comes with the compiler, so there is nothing to install. Its modules start with `std`:

| Module | For | How to use it |
| --- | --- | --- |
| `std.env` | What the program was started with | [High](std-env-high.md), [medium](std-env-medium.md), [low](std-env-low.md) |
| `std.io` | The keyboard and files | [High](std-io-high.md), [medium](std-io-medium.md), [low](std-io-low.md) |
| `std.string` | Text. At the medium and low levels, strings need it | [High](std-string-high.md), [medium](std-string-medium.md), [low](std-string-low.md) |

Each library has one page for each [level](levels.md), with the examples written in the syntax of that level.

More modules will come. Libraries written by others need a package manager, which does not exist yet. Until then, a program can be split into [modules](modules.md) of its own.

## Use a library

`import` makes a module available under the last part of its name:

```aion
import std.io

io.write_file("greeting.txt", "Hello, AION!")
println(io.read_file("greeting.txt"))
```

```output
Hello, AION!
```

Name the functions to use them without the module:

```aion
import std.io.{write_file, read_file}

write_file("greeting.txt", "Hello!")
println(read_file("greeting.txt"))
```

```output
Hello!
```

A file can use a library at any level, whatever the level of the library itself.

## Always there

These need no import:

| | |
| --- | --- |
| `println(value)` | Writes a value and ends the line. `println()` only ends it |
| `print(value)` | Writes a value and leaves the line open |
| `len(list)` | How many elements a [list](lists.md) has, or keys a [map](maps.md) |
| `list.append(value)` | Adds an element to the end of a list |
| `list.insert`, `pop`, `remove`, `clear`, `sort`, `reverse`, `contains`, `find` | [Change and search a list](lists.md) |
| `map.contains`, `get`, `remove`, `clear`, `keys`, `values` | [Look up and change a map](maps.md) |
| `string(value)` | The [text](strings.md) of a value |
| `int(value)`, `u8(value)`, `float(value)` and the other [number types](numbers.md) | Converts a number, or a text that holds one |
