# std.io at the medium level

Reads what is typed, and reads and writes files. Import it with `import std.io`. Writing to the screen needs no import: use [`print` and `println`](libraries.md#always-there).

| Function | Gives |
| --- | --- |
| [`io.input(prompt)`](std-io-medium.md#input) | `string` |
| [`io.read_line()`](std-io-medium.md#read-line) | `string` |
| [`io.read_file(path)`](std-io-medium.md#read-file) | `string` |
| [`io.read_lines(path)`](std-io-medium.md#read-lines) | `list[string]` |
| [`io.write_file(path, text)`](std-io-medium.md#write-file) | |
| [`io.append_file(path, text)`](std-io-medium.md#append-file) | |
| [`io.delete_file(path)`](std-io-medium.md#delete-file) | |
| [`io.list_folder(path)`](std-io-medium.md#list-folder) | `list[string]` |
| [`io.exists`, `create_folder`, `copy_file` and more](std-io-medium.md#files-and-folders) | |

All of them can fail, which throws an [error](errors.md). Handle it with `try` and `catch`, or write `throws` in the function that calls it, as some examples here do in `main`. The functions are the same at the [high](std-io-high.md) and [low](std-io-low.md) levels. A file that keeps a text in a variable also needs [`std.string`](std-string-medium.md).

## input

`string io.input(prompt: string = "")` writes a question and returns the line typed as the answer. It is `print` and [`read_line`](std-io-medium.md#read-line) in one call:

```isimud
levelDefine: medium

import std.io
import std.string

fn main() throws {
    let name = io.input("Your name: ")
    println("Hello, {name}!")
}
```

```input
Ana
```

```output
Your name: Hello, Ana!
```

The question can be left out, as in `io.input()`.

## read_line

`string io.read_line()` waits for a line from the keyboard and returns it, without the line break. To get a number, convert the text:

```isimud
levelDefine: medium

import std.io
import std.string

fn main() throws {
    print("Your name: ")
    let name = io.read_line()
    print("Your age: ")
    try {
        let age = int(io.read_line())
        println("{name} turns {age + 1} next year")
    } catch error {
        println(error)
    }
}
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

`string io.read_file(path: string)` returns the whole text of a file:

```isimud
levelDefine: medium

import std.io

fn main() {
    try {
        println(io.read_file("settings.txt"))
    } catch error {
        println("Using the defaults: {error}")
    }
}
```

```output
Using the defaults: cannot read "settings.txt": No such file or directory
```

A path starts from the directory where the program runs. `/` works on every system. The text must be UTF-8.

## read_lines

`list[string] io.read_lines(path: string)` returns the lines of a file, without the line breaks:

```isimud
levelDefine: medium

import std.io
import std.string

fn main() throws {
    io.write_file("shopping.txt", "bread\nmilk\n")
    for item in io.read_lines("shopping.txt") {
        println("- {item}")
    }
}
```

```output
- bread
- milk
```

## write_file

`io.write_file(path: string, text: string)` creates a file with a text. If the file exists, the text replaces all it held.

```isimud
levelDefine: medium

import std.io

fn main() {
    try {
        io.write_file("missing/notes.txt", "Buy bread")
        println("Saved")
    } catch error {
        println(error)
    }
}
```

```output
cannot write "missing/notes.txt": No such file or directory
```

## append_file

`io.append_file(path: string, text: string)` adds a text to the end of a file, and creates the file if it does not exist. It adds no line break by itself.

```isimud
levelDefine: medium

import std.io

fn main() throws {
    io.append_file("log.txt", "started\n")
    io.append_file("log.txt", "done\n")
    print(io.read_file("log.txt"))
}
```

```output
started
done
```

## delete_file

`io.delete_file(path: string)` deletes a file. It does not go to the trash. A folder is not deleted, and gives an error.

```isimud
levelDefine: medium

import std.io

fn main() throws {
    io.write_file("old.txt", "")
    io.delete_file("old.txt")
    try {
        io.delete_file("old.txt")
    } catch error {
        println(error)
    }
}
```

```output
cannot delete "old.txt": No such file or directory
```

## list_folder

`list[string] io.list_folder(path: string)` returns the names of the files and folders in a folder, sorted, with capital letters before small ones. Use `"."` for the folder where the program runs.

```isimud
levelDefine: medium

import std.io
import std.string

fn main() {
    try {
        for name in io.list_folder("photos") {
            println(name)
        }
    } catch error {
        println(error)
    }
}
```

```output
cannot list "photos": No such file or directory
```

The names come without the path of the folder. To open one of them, put it back, as in `"photos/{name}"`.

## Files and folders

| Function | Gives | |
| --- | --- | --- |
| `io.exists(path)` | `bool` | Whether something is there. Also `is_file`, `is_folder` and `is_link`, for a [link](std-os-medium.md#links) |
| `io.file_size(path)` | `int` | How many bytes a file has |
| `io.modified(path)` | `float` | When it last changed, as [`time.now()`](std-time.md) gives it |
| `io.create_folder(path)` | | Creates a folder and those around it. Nothing happens if it is there |
| `io.delete_folder(path)` | | Deletes an empty folder. `io.delete_folder(path, true)` also deletes all that is in it |
| `io.rename(from, to)` | | Gives a file or folder another name or place on the same disk, and replaces a file there |
| `io.copy_file(from, to)` | | Copies a file, and replaces one that is there |
| `io.walk(path)` | `list[string]` | The paths of all files in a folder and in those inside |
| `io.current_folder()` | `string` | Where paths that are not absolute start |

```isimud
levelDefine: medium

import std.io

fn main() throws {
    io.create_folder("music/rock")
    io.write_file("music/rock/song.txt", "la la")
    io.copy_file("music/rock/song.txt", "music/copy.txt")
    println(io.walk("music"))
    println("{io.is_folder("music")} {io.file_size("music/copy.txt")}")
    io.delete_folder("music", true)
    println(io.exists("music"))
}
```

```output
["music/copy.txt", "music/rock/song.txt"]
true 5
false
```

`exists`, `is_file` and `is_folder` never fail. Deleting a folder deletes the links in it, and not what they lead to. [`std.path`](std-path.md) takes paths apart and joins them.

## Not there yet

Files are read and written whole and as text. Reading them piece by piece, as bytes, is only possible at the [low](std-io-low.md) level.
