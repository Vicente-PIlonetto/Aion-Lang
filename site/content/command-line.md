# Command line

| Command | What it does |
| --- | --- |
| `isimud init` | Makes a [project](#projects) in this folder |
| `isimud new game` | Makes a project in a new folder, `game` |
| `isimud run` | Compiles and runs the project of this folder |
| `isimud run main.imud` | Compiles and runs a program |
| `isimud run main.imud one two` | Does the same, and gives the program the [arguments](std-env-high.md) `one` and `two` |
| `isimud build main.imud` | Writes a native executable to `build/main` |
| `isimud build main.imud -o app` | Writes the executable to `app` |
| `isimud build main.imud --release` | Takes longer to compile, for a [faster program](#release-builds) |
| `isimud build main.imud --small` | Writes a [small executable](#small-programs) |
| `isimud profile main.imud` | Runs a program and notes [what it does most](#profiles) |
| `isimud run --release main.imud` | Does the same and runs it |
| `isimud build shapes.imud --shared` | Writes a [library that C can use](c-and-rust.md#a-library-for-other-programs) to `build` |
| `isimud build kernel.imud --target x86_64-none` | Writes a [program without a system](kernels.md) to `build/kernel.elf` |
| `isimud build main.imud --emit-llvm` | Prints the LLVM IR instead of building |
| `isimud build main.imud --emit-asm` | Writes the assembly of the processor to `build/main.s`, or where `-o` says. `--release` shows it optimized |
| `isimud debug main.imud` | Compiles a program and opens it in a [debugger](debugging.md) |
| `isimud check main.imud` | Reports errors without building |
| `isimud test` | Runs the [tests](testing-high.md) of the project |
| `isimud test shapes.imud` | Runs those of a file, or of the files in a folder |
| `isimud bind sqlite3.h -o sqlite.imud` | Writes the [declarations of a C header](c-and-rust.md#declarations-from-a-header) in Isimud |
| `isimud convert main.imud --to medium` | Writes a file at [another level](#change-the-level-of-a-file) |
| `isimud fmt` | Writes the files of the project with the [usual spaces](#format-code) |
| `isimud add ../shapes` | Uses a [package](packages.md), from a folder or a Git repository. `isimud remove shapes` stops that |
| `isimud add python.numpy` | Uses a [package of Python](packages.md#packages-of-python-and-javascript), or of npm with `javascript.lodash` |
| `isimud fetch` | Downloads the packages of the project. `--update` looks for newer ones |
| `isimud clean` | Deletes what the project built |
| `isimud lsp` | Starts the language server, which [editors](editors.md) talk to |
| `isimud complete main.imud --at 3:14` | Lists what could be written at line 3, column 14, for editors |
| `isimud` | Shows the version, your system and the commands |
| `isimud update` | Gets the [newest version](install.md#update) and installs it |
| `isimud update --check` | Only says whether there is a newer version |
| `isimud about` | Shows the version, your system, the license and links |
| `isimud --version` | Shows only the version, for scripts |
| `isimud --help` | Shows the commands |

Give the main file only. The compiler finds the files it [imports](modules.md).

## Release builds

`--release` optimizes a program, which then often runs several times faster. For `isimud run` it goes before the file, as what follows the file is for the program.

Use it for what you give to others or measure. The checks stay: integers that overflow, wrong indexes and `null` still end the program with a panic. One thing can differ: memory that you [ask for](std-memory-low.md) and never use is not taken from the system.

### Small programs

`--small` is like `--release`, but makes a smaller executable. On Linux it also leaves out the names of functions, which only tools for developers use. Some programs are a little slower than with `--release`.

### Profiles

The compiler can only guess which parts of a program run often. A profile tells it, which makes some programs faster:

```bash
isimud profile main.imud one two
isimud build main.imud --release --profile build/main.profile
```

`isimud profile` runs the program with its arguments and notes what it does. Let it do what it usually does, with typical data. The program is slower during that run. Make a new profile now and then: one of an older version of the program still works, but what changed since then gets nothing from it.

It needs `llvm-profdata`, which comes with LLVM. If your system has it in a package of its own, that is often `llvm`.

### Large programs

A large program is compiled in several parts at the same time. The parts that did not change are kept, so the next build is quicker. With `--release` or `--small`, this needs Linux and the linker `lld` from the same LLVM as clang. Without it, the program is compiled as one, which takes longer.

### What is kept

The compiler keeps its compiled runtime and the parts of large programs in a folder of your user. The parts take up to 1 GB there, and those of release builds another one; then the oldest are deleted. You can delete that folder at any time, or choose another with `ISIMUD_CACHE`:

| System | Folder |
| --- | --- |
| Linux | `~/.cache/isimud` |
| macOS | `~/Library/Caches/isimud` |
| Windows | `%LOCALAPPDATA%\isimud\cache` |

## Projects

A project is a folder with an `isimud.toml`. In it and in the folders inside it, `isimud run`, `isimud build`, `isimud check`, `isimud test` and `isimud fmt` need no file:

```bash
isimud new game
cd game
isimud run
```

`isimud new` makes these files, and starts a Git repository if the folder is not in one:

| File | What it is |
| --- | --- |
| `isimud.toml` | The name of the project and its main file |
| `src/main.imud` | The program, which starts with a greeting |
| `.gitignore` | Keeps the folder `build` out of Git |

`isimud init` does the same in the folder where you are. It overwrites nothing: a `src/main.imud` or `main.imud` that is already there becomes the program of the project.

This is the whole `isimud.toml` at first:

```toml
[package]
name = "game"
main = "src/main.imud"
```

The name is also that of the executable, which `isimud build` writes to `build/game`. It can also have a `version`, such as `"1.0.0"`, and [packages, C and Rust](packages.md). To give the program arguments, write them after `--`, as in `isimud run -- one two`.

| Option of `init` and `new` | What it does |
| --- | --- |
| `--level low` | Writes the program at another [level](levels.md): `high`, `medium` or `low` |
| `--lib` | Makes a [library](packages.md#make-a-library), which other projects can use |
| `--name game` | Gives the project another name than that of the folder |
| `--no-git` | Starts no repository |

## Format code

`isimud fmt` writes files with the usual spaces, indentation and empty lines. It takes files and folders, and in a project it needs neither. Nothing else changes: lines break where you broke them, and comments stay. Files with errors of syntax stay as they are.

| Option | What it does |
| --- | --- |
| `--check` | Changes nothing. Names the files that would change, and fails if there are any |
| `--stdin` | Formats the text of standard input and prints it, for editors |

In VS Code, *Format Document* does the same.

## Change the level of a file

`isimud convert` writes a file at another [level](levels.md), `high`, `medium` or `low`, and the program does the same as before:

```bash
isimud convert main.imud --to medium
```

It writes the types that a file leaves out, keeps the comments, and changes what would give another result, such as `7 / 2` and `items[-1]`. The other files stay as they are, since files of different levels [work together](levels.md#use-them-together).

Not everything has a counterpart. Pointers only exist at the low level, for example, and a function that nothing calls may not say which types it takes. The command then names each such line and leaves the file as it was. It also does so if the result would not compile.

| Option | What it does |
| --- | --- |
| `--to low` | Says which level to write |
| `--stdin` | Reads the text from standard input and prints the result, for editors |

In VS Code, *Isimud: Change the Level of This File* does the same.

## Warnings

An error stops the build. A warning tells of something that may be wrong, such as [memory that nothing frees](std-memory-low.md#mistakes-that-the-compiler-finds), and the program is built and runs.

With `--strict`, `isimud check`, `build`, `run` and `test` fail if there are any, as you may want before you publish a program. In `isimud run` it goes before the file. Warnings of the [packages](packages.md) that you use are not shown.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | The program has errors or could not be built, a test failed, `isimud fmt --check` found something, or there were warnings with `--strict` |
| 2 | The command was not understood |
| 101 | The program panicked |

`isimud run` ends with the exit code of the program.

## Environment

`ISIMUD_CLANG` names the clang to use. Without it, the compiler looks for `clang` in your `PATH`.

`ISIMUD_LANGUAGE` chooses the language for the errors in programs: `portuguese` or `spanish`. A file with
[reserved words](levels.md#reserved-words-in-portuguese-and-spanish) in one of them has its errors in that language anyway.

`NO_COLOR`, with any value that is not empty, turns off the colors of `isimud` and `isimud about`. They also stay off
when the output goes to a file or another program.

## Options of `check`

These help editors and other tools:

| Option | What it does |
| --- | --- |
| `--json` | Prints each error and warning to standard output as a line of JSON, with `severity`, which is `error` or `warning`, `file`, `line`, `column`, `endLine`, `endColumn`, `message` and `help` |
| `--stdin` | Reads the text of the file from standard input, for changes that are not saved |
| `--module` | Accepts a file without `main`, such as one that others import |

Lines and columns start at 1. Columns count characters, and the end is just after the last one.

## What `complete` prints

`isimud complete` prints each suggestion as a line of JSON, with `label`, `kind`, `detail` and
`takesValues`. The `kind` is one of `variable`, `function`, `method`, `struct`, `enum`, `variant`,
`field`, `module`, `type` and `keyword`. The `detail` has the type or how it is declared, and
`takesValues` tells whether a call needs values, or is `null` for what is not called.

The file may be unfinished or have errors. `--stdin` works as in `check`.
