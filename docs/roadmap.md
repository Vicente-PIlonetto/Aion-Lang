# Roadmap

A direction, not a promise. ADRs may refine it. The
[changelog](../CHANGELOG.md) says what each change brought.

## Where it stands

No version has been released yet: 0.1.0-dev has all of what is marked as done below.

| Version | Theme | State |
| --- | --- | --- |
| 0.1 | Foundation | Done |
| 0.2 | Basic language | Done |
| 0.3 | Modules, data and levels | Done |
| 0.4 | Memory and C | Done |
| 0.5 | Systems | Done |
| 0.6 | Objects | Done |
| 0.7 | Runtime | Done |
| 0.8 | Library | Time, folders, processes and networks are done. Reflection waits |
| **Now** | Stabilization | **In progress** |
| Now | Performance | In progress |
| 0.9 | Ecosystem | Planned |
| **First stable** | Stable | Named after its year, as in 27.0 |

Memory and systems used to come after objects. They moved ahead because calling C, and later
Harpia Linux, depend on them and not on classes. In older documents, 0.4 stands for
objects, 0.5 for memory and 0.6 for systems.

## What works

- **Language**: variables, functions, `if`, loops, `match`, structs, enums, lists, maps, strings,
  numbers of every size with checked arithmetic, and errors that a program can handle.
- **Levels**: `high`, close to Python; `medium`, with braces; `low`, close to Rust and C.
- **Memory and C**, at the low level: pointers, arrays, views, memory that the program takes and
  gives back, and calls between AION, C and Rust.
- **Systems**, at the low level: programs without an operating system for x86-64 and 64-bit ARM,
  with `asm` and access to devices. Small kernels start in QEMU.
- **Objects**, at all levels: classes with constructors, destructors, private and protected members
  and abstract methods, interfaces, generics with bounds, `any`, tuples, and `Node?` for an
  object or `null`. A collector frees objects that lead back to themselves.
- **Library**: `std.io` for the keyboard and files, `std.string` for text, `std.env` for the
  arguments of a program, `std.math`, `std.time`, `std.random`, `std.path`, `std.process` for other
  programs, and `std.net` for connections.
- **Runtime**: threads with `async` and `await`, values that they share with `Shared`, and channels between them.
- **Tools**: `aion build`, `run` and `check`, installers, a VS Code extension, and this
  documentation, whose examples are tested.

## What comes, in order

### Stabilization

Before the language grows again, what it has must be reliable: known defects fixed, tests of the runtime under
sanitizers, continuous fuzzing, and documents that agree with the code. Most of it is done:
[ADR 0049](decisions/0049-reliability.md) says how the compiler and the runtime are checked now.

### Performance

Speed that is measured. [Benchmarks](https://github.com/Vicente-PIlonetto/Aion-Lang/blob/main/benchmarks/README.md) compare the same programs in AION, C, Rust, Go and
Python. Done, as [ADR 0050](decisions/0050-performance.md) describes: `--release`, the runtime compiled once and
joined with the program, and lists that move instead of being copied. [ADR 0051](decisions/0051-objects-and-maps.md)
added cheaper objects, maps and indexes. Next, in the order that the measurements suggest:

- Cheaper checks of the stack and fewer counted references, with an analysis of whole programs. This waits for a
  representation between HIR and LLVM IR, after the first stable version.
- Smaller tables for maps, and cheaper short strings.
- Builds for size, by profile (PGO), and of only the files that changed.

Checks of overflow, indexes and `null` stay in every build.

### 0.8 Library

- Reflection, and code that runs while compiling.
- Encrypted connections.

### 0.9 Ecosystem

- Packaged releases, so that installing needs no Rust, with a graphical installer for Windows
  made with Inno Setup.
- Packages, and a build system that also builds the C and Rust code of a project.
- A language server, a formatter and a test runner.
- Information for debuggers.

### After the first stable version

- Generated bindings and more languages.
- Ownership that the compiler checks, for pointers at the low level. References are counted, so programs
  do not need it to free memory.
- [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI) as a module that comes with AION, for
  programs with windows on Windows, Linux and macOS.
- `aionWeb`, a library that brings AION and Vytra UI to the web.
- Later, the compiler written in AION.

## Version numbers

Until the language is stable, versions are 0.x. Stable versions are named after the year they
come out, as cars are: the first of 2027 would be 27.0, and the next one of that year 27.1. The
year only names a version. It is not a promise of a date.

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
- Real programs written in AION, including first parts of
  [Harpia Linux](https://github.com/Vicente-PIlonetto/harpia-linux).

## Other languages

AION should work alongside existing languages in one project, not replace them. C and Rust come
before the first stable version, which does not wait for any other. The rest follow after it: C++, Swift, Fortran,
assembly, Go, C#, Python, Java, Kotlin, JavaScript, TypeScript and WebAssembly.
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
