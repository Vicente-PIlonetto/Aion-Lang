# Roadmap

A direction, not a promise. ADRs may refine it. The
[changelog](../CHANGELOG.md) says what each change brought.

## Where it stands

Version 0.10.0 has all of what is marked as done below.

| Version | Theme | State |
| --- | --- | --- |
| 0.1 | Foundation | Done |
| 0.2 | Basic language | Done |
| 0.3 | Modules, data and levels | Done |
| 0.4 | Memory and C | Done |
| 0.5 | Systems | Done |
| 0.6 | Objects | Done |
| 0.7 | Runtime | Done |
| 0.8 | Library | Done |
| 0.8 | Stabilization and performance | Done, and measured again with each version |
| 0.9 | Ecosystem | Done |
| 0.10 | Performance II, the system and databases, other languages, VytraUI | Done |
| After 0.10 | Platforms, and towards a compiler written in Isimud | Planned |
| **27.1** | First stable version | Planned |

Memory and systems used to come after objects. They moved ahead because calling C, and later
Harpia Linux, depend on them and not on classes. In older documents, 0.4 stands for
objects, 0.5 for memory and 0.6 for systems.

## What works

- **Language**: variables, functions, `if`, loops, `match`, structs, enums, lists, maps, strings,
  numbers of every size with checked arithmetic, `char`, functions as values, and errors that a program can handle.
- **Levels**: `high`, close to Python; `medium`, with braces; `low`, close to Rust and C.
- **Memory and C**, at the low level: pointers, arrays, views, owners that free their memory, memory that the program
  takes and gives back, and calls between Isimud, C and Rust.
- **Systems**, at the low level: programs without an operating system for x86-64 and 64-bit ARM,
  with `asm` and access to devices. Small kernels start in QEMU.
- **Objects**, at all levels: classes with constructors, destructors, private and protected members
  and abstract methods, interfaces, generics with bounds, `any`, tuples, and `Node?` for an
  object or `null`. A collector frees objects that lead back to themselves.
- **Library**: `std.io` for the keyboard and files, `std.string` for text, `std.env` for the
  arguments of a program, `std.math`, `std.time`, `std.random`, `std.os`, `std.path`, `std.process` for other
  programs, and `std.net` for connections.
- **Runtime**: threads with `async` and `await`, values that they share with `Shared`, and channels between them.
- **Tools**: `isimud build`, `run`, `check`, `test`, `fmt` and `convert`, which writes a file at another
  level, a language server for editors, installers, a VS Code extension, and this documentation, whose examples are tested.

## What comes, in order

### Stabilization

Before the language grows again, what it has must be reliable: known defects fixed, tests of the runtime under
sanitizers, continuous fuzzing, and documents that agree with the code. Most of it is done:
[ADR 0049](decisions/0049-reliability.md) says how the compiler and the runtime are checked now.

### Performance

Speed that is measured. [Benchmarks](https://github.com/Vicente-PIlonetto/Isimud/blob/main/benchmarks/README.md) compare the same programs in Isimud, C, Rust, Go and
Python. Done, as [ADR 0050](decisions/0050-performance.md) describes: `--release`, the runtime compiled once and
joined with the program, and lists that move instead of being copied. [ADR 0051](decisions/0051-objects-and-maps.md)
added cheaper objects, maps and indexes. Since then came [faster maps](decisions/0062-faster-maps.md),
[strings that take less memory](decisions/0064-strings-with-a-smaller-header.md) and [fewer checks of lists](decisions/0076-fewer-repeated-checks.md). Next, as the measurements suggest:

- Finding a key of a map with one place in memory instead of two.

Checks of overflow, indexes and `null` stay in every build.

### 0.9 Ecosystem

- Done: [packaged releases](decisions/0061-releases.md), so that installing needs no Rust, with a graphical installer
  for Windows; [packages](decisions/0059-packages.md) from folders and Git, and the C and Rust code of a project;
  [information for debuggers](decisions/0060-debuggers.md) and `isimud debug`; the language server, `isimud lsp`, the
  formatter, `isimud fmt`, and the test runner, `isimud test`.

### After 0.9, before the first stable version

In this order. Each part ends with programs that prove it and with a page that says what works.

1. **Performance II.** Done: faster maps, values that functions and loops borrow, strings that take less memory,
   builds for size, profiles of what a program does most, compiling only the parts that changed, and benchmarks with
   more kinds of programs, C++ and Rust that checks overflow. Also a representation between HIR and LLVM IR (MIR), with
   warnings, errors for pointers to memory that is gone, and
   [memory with an owner that the compiler checks](decisions/0074-ownership.md), so that low-level programs can be trusted.
2. **The system and databases.** Done: `std.os`, the same on each system: its name and version, processors, memory,
   the user and their folders, permissions, links and signals. Also `decimal`, whose digits are exact, and structs
   made by reading each field by its name, both needed for databases, and
   `std.db` with SQLite, Firebird, PostgreSQL and MySQL: parameters, transactions and connections that can only read.
   Also the [reserved words in Portuguese and Spanish](decisions/0070-reserved-words-in-other-languages.md), to teach with.
   This site is in these languages too, and so are the errors in programs. Functions are
   [values](decisions/0072-functions-as-values.md), as programs with windows need, and lists are sorted by a field.
3. **Other languages.** One way to use code of other languages in a project, whatever connects them: the C ABI,
   generated bindings, an embedded runtime or another process. Done: `isimud bind`, which
   [reads C headers](decisions/0073-c-headers.md) and writes the declarations, and
   [modules for what only Linux or only Windows has](decisions/0079-modules-of-each-system.md), and
   [modules of Python](decisions/0080-python.md), and
   [those of JavaScript and TypeScript](decisions/0081-javascript.md).
4. **[VytraUI](https://github.com/Vicente-PIlonetto/VytraUI)** as the official way to make programs with windows on
   Windows, Linux and macOS, drawn by [the browser of the system](decisions/0083-windows-with-vytra-ui.md). Done: the
   three systems, all the components, and long tasks that do not stop the window.
5. **Platforms.** First parts of `isimudWeb` for servers and browsers, and a design for Android and iOS.
6. **Towards a compiler written in Isimud**: a specification, tests of conformance, and a list of what is missing. The
   compiler in Rust stays the one to trust until the other is proven. LLVM stays.

After the first stable version come tools for games: a library for 2D ones on top of others such as SDL, then an editor.

Also before the first stable version, whenever one fits the part being done:

- **Language**: more in `const fn`, such as `try`, classes and changes between text and fractions.
- **Runtime**: `select`, to wait on several channels at once, and `async` tasks lighter than a thread each.
- **Networks**: encrypted servers, UDP, and HTTP connections that stay open between requests.
- **Editors**: renaming a name everywhere it is used.

### After the first stable version

- Real programs written in Isimud, including first parts of
  [Harpia Linux](https://github.com/Vicente-PIlonetto/harpia-linux).
- More languages and platforms, as they are ready.
- More of `isimudWeb`, with VytraUI on the web.
- The compiler written in Isimud, part by part: lexer and parser, types, optimizations, and at last itself.

## Version numbers

Until the language is stable, versions are 0.x. Stable versions are named after the year they
come out, as cars are: the first one is 27.1, and the next of that year would be 27.2. The
year only names a version. It is not a promise of a date, and there will be no 1.0.

## What the first stable version requires

It comes when it is solid, not on a date. Besides the versions before it:

- A written specification that the compiler and its tests follow.
- A promise that programs which compile with a stable version keep compiling with later ones.
- A way for functions to report failures that their callers handle.
- Information for debuggers.
- Continuous fuzzing of the lexer, parser and code generator, with no known crash or wrong
  result.
- A review of all `unsafe` parts and of the runtime.
- Linux, macOS and Windows required in CI, as they are now.
- Calls to and from C, and to Rust through the C ABI, tested on each supported platform.
- A table of what works with each language and platform: stable, experimental or planned.
- Python, JavaScript and TypeScript used from Isimud, programs with windows through VytraUI, and first parts of
  `isimudWeb`, each proven by an example.

## Other languages

Isimud should work alongside existing languages in one project, not replace them. C and Rust come
first, then Python, JavaScript and TypeScript, which the first stable version needs. The others follow as they are
ready: C++, Zig, Swift, Fortran, assembly, Go, C#, Java, Kotlin, PHP and WebAssembly.
[ADR 0014](decisions/0014-interoperability.md) has the plan. Calls to and from C work today, as do those to Rust libraries with the C ABI. The rest is planned.

## Platforms

| Target | Status |
| --- | --- |
| x86_64 Linux | Tested, required in CI |
| macOS on Apple silicon | Tested, required in CI |
| Windows on x86_64 | Tested, required in CI |
| Everything else | Untested |

## Names

Hermes, Atlas, Argus, Harmonia, Athena and Olympus are provisional names for
future tools. They have not been checked for conflicts.
