# std.io at the high level

Reads what is typed, and reads and writes files. Import it with `import std.io`. Writing to the screen needs no import: use [`print` and `println`](libraries.md#always-there).

| Function | Gives |
| --- | --- |
| [`io.input(prompt)`](std-io-high.md#input) | `string` |
| [`io.read_line()`](std-io-high.md#read-line) | `string` |
| [`io.read_file(path)`](std-io-high.md#read-file) | `string` |
| [`io.read_lines(path)`](std-io-high.md#read-lines) | `list[string]` |
| [`io.write_file(path, text)`](std-io-high.md#write-file) | |
| [`io.append_file(path, text)`](std-io-high.md#append-file) | |
| [`io.delete_file(path)`](std-io-high.md#delete-file) | |
| [`io.list_folder(path)`](std-io-high.md#list-folder) | `list[string]` |

All of them can fail, which raises an [error](errors.md). Handle it with `try`, or the program stops and says what happened. The functions are the same at the [medium](std-io-medium.md) and [low](std-io-low.md) levels.

## input

`io.input(prompt: string = "") -> string` writes a question and returns the line typed as the answer, without the line break. As in Python, the answer is always text. Convert it to get a number:

```aion
levelDefine: high

import std.io

name = io.input("Your name: ")
try:
    age = int(io.input("Your age: "))
    println("{name} turns {age + 1} next year")
except error:
    println(error)
```

```input
Ana
29
```

```output
Your name: Your age: Ana turns 30 next year
```

The output does not show what was typed, `Ana` and `29`.

Without a question, `io.input()` only waits for the line. It is an error if there is no more input, as at the end of a file sent to the program with `<`.

## read_line

`io.read_line() -> string` does the same as `io.input()`, with no question:

```aion
levelDefine: high

import std.io

total = 0
for i in 0..3:
    total += int(io.read_line())
println(total)
```

```input
10
20
12
```

```output
42
```

## read_file

`io.read_file(path: string) -> string` returns the whole text of a file:

```aion
levelDefine: high

import std.io

try:
    println(io.read_file("settings.txt"))
except error:
    println("Using the defaults: {error}")
```

```output
Using the defaults: cannot read "settings.txt": No such file or directory
```

A path starts from the directory where the program runs. `/` works on every system. The text must be UTF-8.

## read_lines

`io.read_lines(path: string) -> list[string]` returns the lines of a file, without the line breaks:

```aion
levelDefine: high

import std.io

io.write_file("shopping.txt", "bread\nmilk\n")
for item in io.read_lines("shopping.txt"):
    println("- {item}")
```

```output
- bread
- milk
```

## write_file

`io.write_file(path: string, text: string)` creates a file with a text. If the file exists, the text replaces all it held.

```aion
levelDefine: high

import std.io

try:
    io.write_file("missing/notes.txt", "Buy bread")
    println("Saved")
except error:
    println(error)
```

```output
cannot write "missing/notes.txt": No such file or directory
```

## append_file

`io.append_file(path: string, text: string)` adds a text to the end of a file, and creates the file if it does not exist. It adds no line break by itself.

```aion
levelDefine: high

import std.io

io.append_file("log.txt", "started\n")
io.append_file("log.txt", "done\n")
print(io.read_file("log.txt"))
```

```output
started
done
```

## delete_file

`io.delete_file(path: string)` deletes a file. It does not go to the trash. A folder is not deleted, and gives an error.

```aion
levelDefine: high

import std.io

io.write_file("old.txt", "")
io.delete_file("old.txt")
try:
    io.delete_file("old.txt")
except error:
    println(error)
```

```output
cannot delete "old.txt": No such file or directory
```

## list_folder

`io.list_folder(path: string) -> list[string]` returns the names of the files and folders in a folder, sorted, with capital letters before small ones. Use `"."` for the folder where the program runs.

```aion
levelDefine: high

import std.io

try:
    for name in io.list_folder("photos"):
        println(name)
except error:
    println(error)
```

```output
cannot list "photos": No such file or directory
```

The names come without the path of the folder. To open one of them, put it back, as in `"photos/{name}"`.

## Not there yet

Files are read and written whole and as text. There is no way yet to read them piece by piece, or to create, move and delete folders.
