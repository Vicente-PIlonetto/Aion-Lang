# std.process at the medium level

Starts other programs, and ends this one. Import it with `import std.process`. It has the same functions at the [high](std-process-high.md) and [low](std-process-low.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `process.run(program, args)` | `Output` | Runs a program until it ends, and keeps what it writes. `input` and `folder` can follow |
| `process.start(program, args)` | `Process` | Starts a program that shares the screen and the keyboard, and goes on. `folder` can follow |
| `process.exit(code)` |  | Ends this program, with 0 or a code up to 255 |
| `process.id()` | `int` | The number that the system gave to this program |

| Of an `Output` | Gives | |
| --- | --- | --- |
| `code` | `int` | 0 if all went well |
| `output` | `string` | What the program wrote |
| `errors` | `string` | What it wrote as errors |
| `ok()` | `bool` | Whether the code is 0 |

| Of a `Process` | Gives | |
| --- | --- | --- |
| `wait()` | `int` | Waits until it ends, and gives its code |
| `is_running()` | `bool` | Whether it still runs |
| `stop()` |  | Ends it at once |

`run`, `start` and the functions of a `Process` can fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-medium.md).

## run

The arguments are a list and reach the program as they are. No shell reads them, so a text that a user typed cannot start something else. The program reads `input`, and starts in `folder`:

```aion
levelDefine: medium

import std.process
import std.string

fn main() throws {
    let sorted = process.run("sort", [], "pear\napple\n")
    print(sorted.output)
    println(sorted.ok())
    try { process.run("no-such-program", []) } catch error { println("it did not start") }
}
```

```output
apple
pear
true
it did not start
```

## Codes

A program that fails is not an error of this one: look at `code`. If a signal ended it, the code is 128 and the number of the signal.

## exit

`process.exit(2)` ends the program at once. What was written is kept, but no `finally` and no `drop` runs.

## Limits

- What a program writes has to be UTF-8 text. On Windows, text in the code page of the console is converted.
- To use what a shell offers, such as `|` or `*`, start the shell: `process.run("sh", ["-c", "ls *.txt"])`. Never put a text from outside into such a command.
- On Windows, `.bat` and `.cmd` files do not start directly, since `cmd` reads arguments by rules with which a text could start other programs.
