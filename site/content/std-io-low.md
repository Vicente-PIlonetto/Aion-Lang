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
| [`io.exists`, `create_folder`, `copy_file` and more](std-io-low.md#files-and-folders) | |
| [`io.open(path)`](std-io-low.md#open) | `io.File` |
| [`io.create(path)`](std-io-low.md#create) | `io.File` |
| [`io.append(path)`](std-io-low.md#append) | `io.File` |
| [`io.stdin()`](std-io-low.md#stdin) | `io.File` |
| [`io.stdout()`](std-io-low.md#stdout) | `io.File` |
| [`io.read(file, into)`](std-io-low.md#read) | `i64` |
| [`io.write(file, bytes)`](std-io-low.md#write) | |
| [`io.close(file)`](std-io-low.md#close) | |

All of them but `stdin` and `stdout` can fail, which throws an [error](errors.md). Handle it with `try` and `catch`, or write `throws` in the function that calls it, as some examples here do in `main`. The functions up to `list_folder` are the same at the [high](std-io-high.md) and [medium](std-io-medium.md) levels. The others work with [views](arrays.md#views) of bytes, which only this level has. They need the C library and an operating system, so they are not for a kernel. A file that keeps a text in a variable also needs [`std.string`](std-string-low.md).

## input

`string io.input(prompt: string = "")` writes a question and returns the line typed as the answer. It is `print` and [`read_line`](std-io-low.md#read-line) in one call:

```isimud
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

`string io.read_line()` waits for a line from the keyboard and returns it, without the line break. To get a number, convert the text:

```isimud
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

`string io.read_file(path: string)` returns the whole text of a file:

```isimud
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

`list[string] io.read_lines(path: string)` returns the lines of a file, without the line breaks:

```isimud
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

```isimud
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

```isimud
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

```isimud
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

`list[string] io.list_folder(path: string)` returns the names of the files and folders in a folder, sorted, with capital letters before small ones. Use `"."` for the folder where the program runs.

```isimud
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

## open

`io.File io.open(path: string)` opens a file to read it piece by piece, from its start. Unlike [`read_file`](std-io-low.md#read-file), this works for files that do not fit in memory or that are not text. This program copies one with a buffer of 4 KiB:

```isimud
levelDefine: low

import std.io
import std.string

fn void copy(source: string, target: string) throws {
    let from: io.File = io.open(source);
    defer io.close(from);
    let to: io.File = io.create(target);
    defer io.close(to);
    var buffer: [u8; 4096] = [0; 4096];
    while true {
        unsafe {
            let count: i64 = io.read(from, buffer[..]);
            if count == 0 {
                break;
            }
            io.write(to, buffer[..count]);
        }
    }
}

fn main() throws {
    io.write_file("notes.txt", "Buy bread\n");
    copy("notes.txt", "copy.txt");
    print(io.read_file("copy.txt"));
}
```

```output
Buy bread
```

A copy of an `io.File` is the same open file. Using it after it was closed is an error, and nothing worse.

## create

`io.File io.create(path: string)` creates a file to write it piece by piece. If the file exists, all it held is lost.

## append

`io.File io.append(path: string)` opens a file to write after its end, and creates it if it does not exist.

## stdin

`io.File io.stdin()` is what is typed, or what is sent to the program with `<` or `|`.

## stdout

`io.File io.stdout()` is where `print` writes. What both write stays in order.

## read

`i64 io.read(from: io.File, into: []u8)` puts the next bytes of a file in a view and returns how many. That can be fewer than fit in the view. Zero means that the file ended. From `stdin` it gives at most one line at a time, with its line break.

```isimud
levelDefine: low

import std.io

fn main() throws {
    var line: [u8; 80] = [0; 80];
    unsafe {
        let count: i64 = io.read(io.stdin(), line[..]);
        io.write(io.stdout(), b"You wrote: ");
        io.write(io.stdout(), line[..count]);
    }
}
```

```input
hello
```

```output
You wrote: hello
```

The bytes can be anything, also half a letter at the end of the view. Nothing checks that they are text.

## write

`io.write(to: io.File, bytes: []u8)` writes all bytes of a view. They may reach the disk only when the file is closed.

## close

`io.close(opened: io.File)` closes a file. It can fail if the disk is full, since this is when the last bytes are written. Use `defer io.close(file)` right after opening it, so that it runs however the function ends.

## Files and folders

| Function | Gives | |
| --- | --- | --- |
| `io.exists(path)` | `bool` | Whether something is there. Also `is_file`, `is_folder` and `is_link`, for a [link](std-os-low.md#links) |
| `io.file_size(path)` | `i64` | How many bytes a file has |
| `io.modified(path)` | `f64` | When it last changed, as [`time.now()`](std-time.md) gives it |
| `io.create_folder(path)` | | Creates a folder and those around it. Nothing happens if it is there |
| `io.delete_folder(path)` | | Deletes an empty folder. `io.delete_folder(path, true)` also deletes all that is in it |
| `io.rename(from, to)` | | Gives a file or folder another name or place on the same disk, and replaces a file there |
| `io.copy_file(from, to)` | | Copies a file, and replaces one that is there |
| `io.walk(path)` | `list[string]` | The paths of all files in a folder and in those inside |
| `io.current_folder()` | `string` | Where paths that are not absolute start |

```isimud
levelDefine: low

import std.io

fn main() throws {
    io.create_folder("music/rock");
    io.write_file("music/rock/song.txt", "la la");
    io.copy_file("music/rock/song.txt", "music/copy.txt");
    println(io.walk("music"));
    println("{io.is_folder("music")} {io.file_size("music/copy.txt")}");
    io.delete_folder("music", true);
    println(io.exists("music"));
}
```

```output
["music/copy.txt", "music/rock/song.txt"]
true 5
false
```

`exists`, `is_file` and `is_folder` never fail. Deleting a folder deletes the links in it, and not what they lead to. [`std.path`](std-path.md) takes paths apart and joins them.

## Not there yet

There is no way yet to go to another place in an open file.
