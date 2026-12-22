# Command line

| Command | What it does |
| --- | --- |
| `aion run main.aion` | Compiles and runs a program |
| `aion run main.aion one two` | Does the same, and gives the program the [arguments](std-env-high.md) `one` and `two` |
| `aion build main.aion` | Writes a native executable to `build/main` |
| `aion build main.aion -o app` | Writes the executable to `app` |
| `aion build shapes.aion --shared` | Writes a [library that C can use](c-and-rust.md#a-library-for-other-programs) to `build` |
| `aion build kernel.aion --target x86_64-none` | Writes a [program without a system](kernels.md) to `build/kernel.elf` |
| `aion build main.aion --emit-llvm` | Prints the LLVM IR instead of building |
| `aion check main.aion` | Reports errors without building |
| `aion complete main.aion --at 3:14` | Lists what could be written at line 3, column 14, for editors |
| `aion` | Shows the version, your system and the commands |
| `aion update` | Gets the [newest version](install.md#update) and installs it |
| `aion update --check` | Only says whether there is a newer version |
| `aion about` | Shows the version, your system, the license and links |
| `aion --version` | Shows only the version, for scripts |
| `aion --help` | Shows the commands |

Give the main file only. The compiler finds the files it [imports](modules.md).

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | The program has errors, or could not be built |
| 2 | The command was not understood |
| 101 | The program panicked |

`aion run` ends with the exit code of the program.

## Environment

`AION_CLANG` names the clang to use. Without it, the compiler looks for `clang` in your `PATH`.

`NO_COLOR`, with any value that is not empty, turns off the colors of `aion` and `aion about`. They also stay off
when the output goes to a file or another program.

## Options of `check`

These help editors and other tools:

| Option | What it does |
| --- | --- |
| `--json` | Prints each error to standard output as a line of JSON, with `file`, `line`, `column`, `endLine`, `endColumn`, `message` and `help` |
| `--stdin` | Reads the text of the file from standard input, for changes that are not saved |
| `--module` | Accepts a file without `main`, such as one that others import |

Lines and columns start at 1. Columns count characters, and the end is just after the last one.

## What `complete` prints

`aion complete` prints each suggestion as a line of JSON, with `label`, `kind`, `detail` and
`takesValues`. The `kind` is one of `variable`, `function`, `method`, `struct`, `enum`, `variant`,
`field`, `module`, `type` and `keyword`. The `detail` has the type or how it is declared, and
`takesValues` tells whether a call needs values, or is `null` for what is not called.

The file may be unfinished or have errors. `--stdin` works as in `check`.
