# std.io at the low level

Reads what is typed, and reads and writes files. Import it with `import std.io`. Writing to the screen needs no import: use [`print` and `println`](libraries.md#always-there).

| Function | Gives |
| --- | --- |
| [`io.input(prompt)`](std-io-low.md#input) | `string` |
| [`io.read_line()`](std-io-low.md#read-line) | `string` |
| [`io.read_file(path)`](std-io-low.md#read-file) | `string` |
| [`io.read_lines(path)`](std-io-low.md#read-lines) | `list[string]` |
| [`io.write_file(path, text)`](std-io-low.md#write-file) | |
| [`io.append_file(path, text)`](std-io-low.md#append-file) | |
| [`io.delete_file(path)`](std-io-low.md#delete-file) | |
| [`io.list_folder(path)`](std-io-low.md#list-folder) | `list[string]` |

All of them can fail, which throws an [error](errors.md). Handle it with `try` and `catch`, or write `throws` in the function that calls it, as some examples here do in `main`. The functions are the same at the [high](std-io-high.md) and [medium](std-io-medium.md) levels. They need the C library and an operating system, so they are not for a kernel. A file that keeps a text in a variable also needs [`std.string`](std-string-low.md).

## input

`io.input(prompt: string = "") -> string` writes a question and returns the line typed as the answer. It is `print` and [`read_line`](std-io-low.md#read-line) in one call:

```aion
levelDefine: low

import std.io
import std.string

fn main() throws {
    let name: string = io.input("Your name: ");
    println("Hello, {name}!");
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

`io.read_line() -> string` waits for a line from the keyboard and returns it, without the line break. To get a number, convert the text:

```aion
levelDefine: low

import std.io
import std.string

fn main() throws {
    print("Your name: ");
    let name: string = io.read_line();
    print("Your age: ");
    try {
        let age: i32 = io.read_line().parse::<i32>();
        println("{name} turns {age + 1} next year");
    } catch error {
        println(error);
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

`io.read_file(path: string) -> string` returns the whole text of a file:

```aion
levelDefine: low

import std.io

fn main() {
    try {
        println(io.read_file("settings.txt"));
    } catch error {
        println("Using the defaults: {error}");
    }
}
```

```output
Using the defaults: cannot read "settings.txt": No such file or directory
```

A path starts from the directory where the program runs. `/` works on every system. The text must be UTF-8.

## read_lines

`io.read_lines(path: string) -> list[string]` returns the lines of a file, without the line breaks:

```aion
levelDefine: low

import std.io
import std.string

fn main() throws {
    io.write_file("shopping.txt", "bread\nmilk\n");
    for item in io.read_lines("shopping.txt") {
        println("- {item}");
    }
}
```

```output
- bread
- milk
```

## write_file

`io.write_file(path: string, text: string)` creates a file with a text. If the file exists, the text replaces all it held.

```aion
levelDefine: low

import std.io

fn main() {
    try {
        io.write_file("missing/notes.txt", "Buy bread");
        println("Saved");
    } catch error {
        println(error);
    }
}
```

```output
cannot write "missing/notes.txt": No such file or directory
```

## append_file

`io.append_file(path: string, text: string)` adds a text to the end of a file, and creates the file if it does not exist. It adds no line break by itself.

```aion
levelDefine: low

import std.io

fn main() throws {
    io.append_file("log.txt", "started\n");
    io.append_file("log.txt", "done\n");
    print(io.read_file("log.txt"));
}
```

```output
started
done
```

## delete_file

`io.delete_file(path: string)` deletes a file. It does not go to the trash. A folder is not deleted, and gives an error.

```aion
levelDefine: low

import std.io

fn main() throws {
    io.write_file("old.txt", "");
    io.delete_file("old.txt");
    try {
        io.delete_file("old.txt");
    } catch error {
        println(error);
    }
}
```

```output
cannot delete "old.txt": No such file or directory
```

## list_folder

`io.list_folder(path: string) -> list[string]` returns the names of the files and folders in a folder, sorted, with capital letters before small ones. Use `"."` for the folder where the program runs.

```aion
levelDefine: low

import std.io
import std.string

fn main() {
    try {
        for name in io.list_folder("photos") {
            println(name);
        }
    } catch error {
        println(error);
    }
}
```

```output
cannot list "photos": No such file or directory
```

The names come without the path of the folder. To open one of them, put it back, as in `"photos/{name}"`.

## Not there yet

Files are read and written whole and as text. There is no way yet to read them piece by piece, or to create, move and delete folders.
