# Libraries

A library is a set of functions that a program can import. The standard library comes with the compiler, so there is nothing to install. Its modules start with `std`:

| Module | For |
| --- | --- |
| [`std.db`](std-db.md) | Databases |
| [`std.env`](std-env.md) | What the program was started with, and variables of the system |
| [`std.http`](std-http.md) | Asking servers of the web |
| [`std.io`](std-io.md) | The keyboard, files and folders |
| [`std.javascript`](std-javascript.md) | Using modules of JavaScript and TypeScript |
| [`std.math`](std-math.md) | Roots, angles, logarithms and whole numbers |
| [`std.net`](std-net.md) | Connections to other programs |
| [`std.os`](std-os.md) | The computer, its system, permissions and links |
| [`std.os.linux`](std-os-linux.md) | What only Linux has |
| [`std.os.windows`](std-os-windows.md) | What only Windows has |
| [`std.path`](std-path.md) | The paths of files |
| [`std.process`](std-process.md) | Starting other programs |
| [`std.python`](std-python.md) | Using modules of Python |
| [`std.random`](std-random.md) | Random numbers and choices |
| [`std.string`](std-string.md) | Text |
| [`std.time`](std-time.md) | The clock and dates |
| [`std.vytra`](std-vytra.md) | Programs with windows |

<!-- low -->

Only this level has [`std.memory`](std-memory-low.md), to take memory and give it back.

<!-- medium low -->

At this level, strings need `import std.string`.

<!-- all -->

More modules will come. Libraries written by others come as [packages](packages.md), and a program can be split into [modules](modules.md) of its own. Those of [other languages](other-languages.md) work too.

## Use a library

<!-- high -->

`import` makes a module available under the last part of its name:

```isimud
import std.io

io.write_file("greeting.txt", "Hello, Isimud!")
println(io.read_file("greeting.txt"))
```

```output
Hello, Isimud!
```

Name the functions to use them without the module:

```isimud
import std.io.{write_file, read_file}

write_file("greeting.txt", "Hello!")
println(read_file("greeting.txt"))
```

```output
Hello!
```

<!-- medium -->

`import` makes a module available under the last part of its name:

```isimud
levelDefine: medium

import std.string
import std.io

fn main() throws {
    io.write_file("greeting.txt", "Hello, Isimud!")
    println(io.read_file("greeting.txt"))
}
```

```output
Hello, Isimud!
```

Name the functions to use them without the module:

```isimud
levelDefine: medium

import std.string
import std.io.{write_file, read_file}

fn main() throws {
    write_file("greeting.txt", "Hello!")
    println(read_file("greeting.txt"))
}
```

```output
Hello!
```

<!-- low -->

`import` makes a module available under the last part of its name:

```isimud
levelDefine: low

import std.string
import std.io

fn main() throws {
    io.write_file("greeting.txt", "Hello, Isimud!")
    println(io.read_file("greeting.txt"))
}
```

```output
Hello, Isimud!
```

Name the functions to use them without the module:

```isimud
levelDefine: low

import std.string
import std.io.{write_file, read_file}

fn main() throws {
    write_file("greeting.txt", "Hello!")
    println(read_file("greeting.txt"))
}
```

```output
Hello!
```

<!-- all -->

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
