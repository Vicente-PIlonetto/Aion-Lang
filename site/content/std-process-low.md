# std.process at the low level

Starts other programs, and ends this one. Import it with `import std.process`. It has the same functions at the [high](std-process-high.md) and [medium](std-process-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `process.run(program, args)` | `Output` | Runs a program until it ends, and keeps what it writes. `input` and `folder` can follow |
| `process.shell(command)` | `Output` | Runs a command in the shell of the system. `input` and `folder` can follow |
| `process.start(program, args)` | `Process` | Starts a program that shares the screen and the keyboard, and goes on. `folder` can follow |
| `process.exit(code)` |  | Ends this program, with 0 or a code up to 255 |
| `process.id()` | `i64` | The number that the system gave to this program |

| Of an `Output` | Gives | |
| --- | --- | --- |
| `code` | `i64` | 0 if all went well |
| `output` | `string` | What the program wrote |
| `errors` | `string` | What it wrote as errors |
| `ok()` | `bool` | Whether the code is 0 |

| Of a `Process` | Gives | |
| --- | --- | --- |
| `wait()` | `i64` | Waits until it ends, and gives its code |
| `is_running()` | `bool` | Whether it still runs |
| `stop()` |  | Ends it at once |

`run`, `shell`, `start` and the functions of a `Process` can fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-low.md).

## run

The arguments are a list and reach the program as they are. No shell reads them, so a text that a user typed cannot start something else. The program reads `input`, and starts in `folder`:

```isimud
levelDefine: low

import std.process

fn main() throws {
    let sorted: process.Output = process.run("sort", [], "pear\napple\n");
    print(sorted.output);
    println(sorted.ok());
    try { process.run("no-such-program", []); } catch error { println("it did not start"); }
}
```

```output
apple
pear
true
it did not start
```

## shell

`process.shell("ls *.txt | wc -l")` runs a command as if you typed it, with `|`, `*`, `>` and the variables of the system. It gives an `Output`, as `run` does:

```isimud
levelDefine: low

import std.process

fn main() throws {
    let found: process.Output = process.shell("echo apple && echo pear");
    print(found.output);
    println(process.shell("exit 3").code);
}
```

```output
apple
pear
3
```

- **Never put a text from outside into a command.** The shell reads all of it, so a name such as `x; rm -r .` would delete files. Use `run`, whose arguments no shell reads.
- The shell is `sh` on Linux and macOS and `cmd` on Windows, and most commands differ between them.
- A command that the shell does not find is not an error: its `code` is not 0, and `errors` says why.

## Codes

A program that fails is not an error of this one: look at `code`. If a signal ended it, the code is 128 and the number of the signal.

## exit

`process.exit(2)` ends the program at once. What was written is kept, but no `finally` and no `drop` runs.

## Limits

- What a program writes has to be UTF-8 text. On Windows, text in the code page of the console is converted.
- On Windows, `.bat` and `.cmd` files do not start directly, since `cmd` reads arguments by rules with which a text could start other programs.
