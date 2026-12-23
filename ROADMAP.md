# Roadmap

A direction, not a promise. ADRs may refine it. [Tasks](TASKS.md) has the details, and the
[changelog](CHANGELOG.md) what each change brought.

## Where it stands

No version has been released yet: 0.1.0-dev has all of what is marked as done below.

| Version | Theme | State |
| --- | --- | --- |
| 0.1 | Foundation | Done, except for continuous fuzzing |
| 0.2 | Basic language | Done |
| 0.3 | Modules, data and levels | Done |
| 0.4 | Memory and C | Done |
| 0.5 | Systems | Done |
| **0.6** | Objects | **Next** |
| 0.7 | Runtime | Planned |
| 0.8 | Library | Planned |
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
- **Library**: `std.io` for the keyboard and files, `std.string` for text, and `std.env` for the
  arguments of a program.
- **Tools**: `aion build`, `run` and `check`, installers, a VS Code extension, and this
  documentation, whose examples are tested.

## What comes, in order

### Left from 0.1

- Continuous fuzzing.

### 0.6 Objects

- Generics, `any`, methods, interfaces and classes are done.
- Destructors, objects as errors, the `for` of C and operators on bits are done.
- Constructors, private and protected members, abstract classes, and functions of a class are done.
- Variables outside functions at all levels, tuples, and objects that can be `null` are done.
- Interfaces that take types, bounds, and a collector for objects that lead back to themselves are done.
- What common algorithms need, each tested at the levels where people write it.

### 0.7 Runtime

- Threads, and values that can be shared between them.
- `async` and `await`.

### 0.8 Library

- Time, mathematics, random numbers, directories, processes and networks.
- Reflection, and code that runs while compiling.

### 0.9 Ecosystem

- Packaged releases, so that installing needs no Rust, with a graphical installer for Windows
  made with Inno Setup.
- Packages, and a build system that also builds the C and Rust code of a project.
- A language server, a formatter and a test runner.
- Optimized builds, and information for debuggers.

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
- Optimized builds, and information for debuggers.
- Continuous fuzzing of the lexer, parser and code generator, with no known crash or wrong
  result.
- A review of all `unsafe` parts and of the runtime.
- Linux, macOS and Windows required in CI.
- Calls to and from C, and to Rust through the C ABI, tested on each supported platform.
- Real programs written in AION, including first parts of
  [Harpia Linux](https://github.com/Vicente-PIlonetto/harpia-linux).

## Other languages

AION should work alongside existing languages in one project, not replace them. C and Rust come
before the first stable version, which does not wait for any other. The rest follow after it: C++, Swift, Fortran,
assembly, Go, C#, Python, Java, Kotlin, JavaScript, TypeScript and WebAssembly.
[ADR 0014](docs/architecture/adr/0014-interoperability.md) has the plan. None of it works yet.

## Platforms

| Target | Status |
| --- | --- |
| x86_64 Linux | Tested, required in CI |
| macOS on Apple silicon | Tests run in CI, not required |
| Windows on x86_64 | Tests run in CI, not required |
| Everything else | Untested |

## Names

Hermes, Atlas, Argus, Harmonia, Athena and Olympus are provisional names for
future tools. They have not been checked for conflicts.
