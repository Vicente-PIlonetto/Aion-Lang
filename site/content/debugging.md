# Find mistakes with a debugger

A debugger stops a program at a line, shows what its variables have, and goes on step by step. On Linux, `isimud debug` compiles a program and opens it in [gdb](https://sourceware.org/gdb/), which you install from your system. On Windows and macOS, use [another debugger](#other-debuggers).

```bash
isimud debug main.imud
```

In a project, `isimud debug` needs no file. What follows the file, or `--`, is for the program, as in `isimud debug main.imud one two`.

## A first session

This program has a mistake:

```isimud
fn average(numbers: list[int]) -> int:
    total = 0
    for number in numbers:
        total = number
    return total // len(numbers)

print(average([4, 8, 12]))
```

```output
4
```

The average is 8. To see what happens, stop at line 5, where the function returns:

```text
(gdb) break main.imud:5
(gdb) run
Breakpoint 1, average (numbers={...}) at main.imud:5
5           return total // len(numbers)
(gdb) info locals
total = 12
number = 12
```

`total` is 12 and not 24, as line 4 has `=` in place of `+=`.

| Command | What it does |
| --- | --- |
| `break main.imud:5` | Stops whenever the program gets to line 5 |
| `break average` | Stops when the function starts |
| `run` | Starts the program |
| `next` | Runs one line |
| `step` | Does the same, but goes into the functions that it calls |
| `finish` | Runs until the function returns |
| `continue` | Runs until the next stop |
| `info locals`, `info args` | Show the variables and the parameters |
| `print total` | Shows one variable. `print *node` shows the fields of an object |
| `backtrace` | Shows which function called which |
| `quit` | Ends it |

## What you see

- Strings, lists and maps show what is in them. For an object there is its address, as several variables can have the same one.
- For an enum, `variant` says which one it is. Only the fields of that one mean something.
- A variable shows up once it has its first value. Below the high level, that is only until its block ends.
- `step` goes past the functions of the standard library.
- A value of type `any`, an interface, an error, a `Shared` or a `Channel` only shows an address.

## Other debuggers

`isimud build` always writes what debuggers need, except with `--release`. That is DWARF on Linux and macOS, for gdb or lldb, and a `.pdb` file next to the program on Windows, for the debugger of Visual Studio or WinDbg. gdb cannot read that one.

Only gdb on Linux is tested, and only there strings, lists and maps show what is in them. Elsewhere you see how they are kept in memory: a header with the `length`, and then the first item.

## VS Code

The [extension](editors.md#vs-code) lets you click next to a line to stop there. To start programs from the editor on Linux, also install the extension *C/C++* of Microsoft and gdb. Write the script that shows the values of Isimud once:

```bash
isimud debug --script > ~/.isimud/gdb.py
```

Then add this to `.vscode/launch.json`, with the name of your program:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "Isimud",
      "type": "cppdbg",
      "request": "launch",
      "program": "${workspaceFolder}/build/main",
      "cwd": "${workspaceFolder}",
      "MIMode": "gdb",
      "setupCommands": [
        { "text": "-enable-pretty-printing" },
        { "text": "source ~/.isimud/gdb.py" }
      ]
    }
  ]
}
```

Run `isimud build` before you start it with F5.
