# Tasks

## 0.1 Foundation

- [x] Workspace, CLI, diagnostics
- [x] Grammar for the v0.1 subset
- [x] Lexer, parser and syntax tree
- [x] Type checking of expressions
- [x] Native code generation and linking
- [x] Hello World as a verified native executable
- [x] CI on Linux
- [x] Coverage-guided fuzzing (ADR 0049)
- [x] CI on macOS
- [x] CI on Windows
- [x] License: MIT or Apache-2.0

## 0.2 Basic language

- [x] `let`, `var` and assignment
- [x] Function parameters, results and `return`
- [x] `if`, `while`, `loop`, `break`, `continue`
- [x] `float` and sized integers
- [x] `f32`, `i128` and `u128`
- [x] Decide when the MIR arrives (ADR 0005: with ownership)
- [x] Compound assignment (`+=` and friends) and `for` over ranges
- [x] Strings built at run time: reference counting, `+`, comparison, interpolation
- [x] A clear error for stack overflow

## 0.3 Modules

- [x] `import`, `public` and one module per file (ADR 0010)
- [x] Structs, copied by value (ADR 0011)
- [x] Enums and `match` (ADR 0012)
- [x] Levels: `high`, `medium` and `low` (ADR 0013)
- [x] Parameters without types in high-level files (ADR 0015)
- [x] Division as in Python in high-level files (ADR 0016)
- [x] Compare structs and enums with `==`
- [x] Lists, copied by value (ADR 0017)
- [x] Errors that a program can handle, at every level (ADR 0018)
- [x] `finally`
- [x] Types of errors (ADR 0026)
- [x] `std.io` (ADR 0019): read lines and files, write files
- [x] A part of the documentation for libraries, apart from the language
- [x] `println` ends the line and `print` does not
- [x] `std.string`, which strings need at the medium and low levels (ADR 0020)
- [x] Letters outside ASCII typed in the Windows console
- [x] Arguments of the program
- [x] List and delete files
- [x] Remove, sort, search and slice lists (ADR 0021)
- [x] Sizes in the names of low-level numbers, `as` and `parse` (ADR 0022)
- [x] Join lists with `+`
- [x] Maps (ADR 0024)
- [x] Parameters with a default (ADR 0025), and `io.input` as in Python
- [x] Lessons of the documentation for each level
- [x] The type of a function before its name below the high level, and `private` (ADR 0027)

## 0.4 Memory and C

ADR 0023 describes it.

- [x] Approve ADR 0023
- [x] `*T`, `&x`, `*p`, `null` and `unsafe`
- [x] `defer`
- [x] `std.memory`: `alloc`, `free`, `resize`, `copy` and `size_of`
- [x] `unsafe fn`, for functions that only an `unsafe` block can call
- [x] Arrays of a fixed size, `[T; N]`, and views, `[]T`
- [x] `std.io` for the low level: read and write bytes in memory of the program, piece by piece,
  without a new string for each line

## 0.5 Systems

ADR 0029 describes it.

- [x] Programs without an operating system or the C library, for x86-64 and 64-bit ARM
- [x] Volatile access to the registers of devices, and `asm`
- [x] Sections, linker scripts, assembly files and the entry of a program
- [x] Small kernels that start in QEMU, also in CI
- [x] Variables outside functions, which interrupts need
- [x] Pages about it on the site

## 0.6 Objects

- [x] `a, b = b, a` in high-level files
- [x] `range`, `str`, single quotes and methods of strings in high-level files (ADR 0031)
- [x] Generics, with the types in brackets, as in `Box[int]` and `fn T first[T](items: list[T])`
      (ADR 0032)
- [x] `any`, with a `match` that tells the types apart (ADR 0033)
- [x] Methods of structs and enums (ADR 0034)
- [x] Pages about generics, `any`, methods, interfaces and classes on the site
- [x] On the site: animations between pages, tabs and levels, placeholders while a page loads, and
      fewer effects for weak computers
- [x] Interfaces (ADR 0035)
- [x] Interfaces that take types, and bounds on the types that functions take (ADR 0044)
- [x] Classes and inheritance (ADR 0036)
- [x] Objects as errors, and `in` and `not in` in high-level files
- [x] `for` as in C, `++` and `--`, operators on bits, variables that get their value later, functions
      declared before they are defined, `text.parse()`, and `for` with two variables (ADR 0038)
- [x] `for` as in C, `++` and `--` in high-level files too
- [x] High-level files pass their integers to functions of the other levels
- [x] Classes that take types and extend others (ADR 0044)
- [x] Values made by choices and loops, powers, text by position, and the built-in functions of Python in
      high-level files (ADR 0039)
- [x] Variables outside functions at all levels, apart from those of a function (ADR 0040)
- [x] The rest of classes: constructors, `private` and `protected`, `abstract`, functions of a type without
      `self` (for factories), constants, and defaults of fields (ADR 0042)
- [x] Tuples and several results (ADR 0043)
- [x] Known algorithms as tested examples (`examples/algorithms`)
- [x] Tuples as the keys of maps
- [x] Objects that can be `null`, as in `Node?` (ADR 0041)
- [x] Free objects that lead back to themselves (ADR 0045)
- [x] Destructors: `fn drop(self)` of a class (ADR 0037)
- [x] Release the variables of a block when it ends, below high level

## 0.7 Runtime

ADR 0047 describes it.

- [x] `async` and `await`, which run a call in another thread
- [x] Copies of what goes from one thread to another, objects too
- [x] `Shared` with `lock`, and `Channel`
- [x] An error for threads that use variables outside functions which can change
- [x] An end for programs whose threads all wait
- [x] A lesson about threads for each level
- [x] `std.math`, with constants of a module of the library

## 0.8 Library

ADR 0048 describes it.

- [x] `std.time`
- [x] `std.random`
- [x] Folders in `std.io`, `std.path`, and variables of the system
- [x] `std.process`
- [x] `std.net`, with TCP
- [x] A secret in the hash of maps
- [ ] Encrypted connections and `https`, which need a decision about TLS
- [ ] Reflection
- [ ] Code that runs while compiling

## Stabilization

- [x] Large variables cannot crash a program whose stack ends
- [x] The code of a program is kept whole on Windows
- [x] Commands reject arguments and repeated options that they would ignore
- [x] Errors line up under wide characters
- [x] The extension checks files with the text of others that are not saved
- [x] The extension runs a file in its folder without an open project
- [x] Coverage-guided fuzzing of the whole compiler, in pull requests and longer each night (ADR 0049)
- [x] Every program of the tests under sanitizers in CI
- [x] The declarations of the runtime checked against its definitions
- [x] The oldest clang that works, tested in CI
- [x] The code generator and the parser in files by responsibility
- [ ] macOS and Windows required before a merge, which is a setting of the repository

## Performance

- [ ] Benchmarks against C, Rust, Go and Python that anyone can repeat
- [ ] Release builds, and builds for size
- [ ] The runtime compiled once and kept
- [ ] Cheaper counted references, lists, maps and strings
- [ ] Limits in CI that notice when something gets slower

## Tools

- [x] Installers that set up `PATH`
- [x] VS Code extension that highlights the code and shows the errors of the compiler
- [x] Suggestions in the VS Code extension, from the compiler (`aion complete`)
- [ ] Publish the extension in the Marketplace
- [x] `aion update`, on Linux, macOS and Windows
- [ ] Graphical installer for Windows, from an Inno Setup script (`.iss`)
- [x] `aion init` and `aion new`, and commands that need no file in a project (ADR 0046)
- [ ] Packaged releases, so that installing needs no Rust

## Other languages

See ADR 0014 and ADR 0028.

- [x] ADR for the C ABI: foreign declarations, their types and ownership
- [x] Call C functions and link native libraries
- [x] Export functions with the C ABI
- [x] Build the C files of a project
- [x] Call Rust code built as a static library
