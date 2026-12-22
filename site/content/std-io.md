# std.io

Reads what is typed, writes to the screen, and reads and writes files. Import it with `import std.io`.

| Function | Gives | Can fail |
| --- | --- | --- |
| [`io.write(text)`](std-io.md#write) | | |
| [`io.read_line()`](std-io.md#read-line) | `string` | Yes |
| [`io.read_file(path)`](std-io.md#read-file) | `string` | Yes |
| [`io.read_lines(path)`](std-io.md#read-lines) | `list[string]` | Yes |
| [`io.write_file(path, text)`](std-io.md#write-file) | | Yes |
| [`io.append_file(path, text)`](std-io.md#append-file) | | Yes |

A function that can fail raises an [error](errors.md). Handle it with `try`, or the program stops and says what happened. At the [medium and low](levels.md) levels, a function that calls it outside a `try` needs `throws`.

## write

`io.write(text: string)` writes a text without ending the line. `print` ends it.

```aion
import std.io

for i in 1..=3:
    io.write("{i} ")
print("go")
```

```output
1 2 3 go
```

## read_line

`io.read_line() -> string` waits for a line from the keyboard and returns it, without the line break. To get a number, convert the text:

```aion
import std.io

io.write("Your name: ")
name = io.read_line()
io.write("Your age: ")
try:
    age = int(io.read_line())
    print("{name} turns {age + 1} next year")
except error:
    print(error)
```

```input
Ana
29
```

```output
Your name: Your age: Ana turns 30 next year
```

The output does not show what was typed, `Ana` and `29`.

It is an error if there is no more input, as at the end of a file sent to the program with `<`.

## read_file

`io.read_file(path: string) -> string` returns the whole text of a file:

```aion
import std.io

try:
    print(io.read_file("settings.txt"))
except error:
    print("Using the defaults: {error}")
```

```output
Using the defaults: cannot read "settings.txt": No such file or directory
```

A path starts from the directory where the program runs. `/` works on every system. The text must be UTF-8.

## read_lines

`io.read_lines(path: string) -> list[string]` returns the lines of a file, without the line breaks:

```aion
import std.io

io.write_file("shopping.txt", "bread\nmilk\n")
for item in io.read_lines("shopping.txt"):
    print("- {item}")
```

```output
- bread
- milk
```

## write_file

`io.write_file(path: string, text: string)` creates a file with a text. If the file exists, the text replaces all it held.

```aion
levelDefine: medium

import std.io

fn main() {
    try {
        io.write_file("missing/notes.txt", "Buy bread")
        print("Saved")
    } catch error {
        print(error)
    }
}
```

```output
cannot write "missing/notes.txt": No such file or directory
```

## append_file

`io.append_file(path: string, text: string)` adds a text to the end of a file, and creates the file if it does not exist. It adds no line break by itself.

```aion
import std.io

io.append_file("log.txt", "started\n")
io.append_file("log.txt", "done\n")
io.write(io.read_file("log.txt"))
```

```output
started
done
```

## Not there yet

Files are read and written whole and as text. There is no way yet to read them piece by piece, to list or delete files, or to get the arguments of the program. On Windows, accented letters typed in the console may be refused.
