# ADR 0014: Work with other languages through the C ABI

Status: accepted as a direction, 2026-12-22. ADR 0028 implements the boundary with C, and calls to Rust
through it. The rest is not implemented.

## Context

A project should be able to combine Isimud with code in other languages instead of asking its
authors to leave them. Later decisions, above all about memory and the build system, must
leave room for that.

## Decision

- The **C ABI** is the one boundary Isimud compiles to. Every other language is reached through
  it, or through its own runtime, which is in turn called through the C ABI.
- Isimud calls the compiler of each language. It never reimplements one.
- What a language needs belongs to an **adapter**: finding its tools, building its files, and
  describing its functions. Adapters work in the build system. The lexer, parser and type
  checker know only foreign functions with C types, not where they come from.
- Declaring or calling a foreign function is unsafe, since the compiler cannot check it. A
  safe function may wrap it, and answers for that.
- Foreign code is only built or run if the project asks for it. Importing an Isimud file never
  runs code of another language while compiling.
- An adapter is announced once tests run it in CI, together with the platforms they cover.

## Contracts

Each has to be specified and tested before the feature that needs it is announced.

| Subject | Starting point |
| --- | --- |
| ABI | The C ABI of the target. Structs cross it only if declared to have the layout of C |
| Types | Sized integers, `float`, `bool` and pointers cross as they are. Strings and enums need an explicit conversion |
| Ownership | Whoever allocates frees. A value crosses as borrowed for the call unless its declaration says that it moves |
| Lifetime | Foreign code keeps an Isimud value only through a handle that it releases |
| Failures | No exception, panic or unwinding crosses the boundary. Adapters turn them into values |
| Threads | A foreign function is called from one thread unless declared safe for more. Reference counts are not atomic, as each thread has its own values (ADR 0047) |
| Callbacks | Plain functions with the C ABI and a pointer to their data. They follow the rule for failures |
| Async | Not before Isimud has its own model. Until then, foreign calls block |
| Runtimes | At most one of each per process, started on first use and owned by its adapter |
| Symbols | Isimud names are mangled. Only exported functions have C names, and two equal ones are an error |
| Security | Foreign code has all the rights of the process. Isolation needs another process or WebAssembly |

## Order

Before the first stable version:

1. Call C functions and link C libraries, static and dynamic.
2. Export Isimud functions with the C ABI.
3. Build the C files of a project with the clang that Isimud already needs.
4. Rust, through `extern "C"` functions and a static library built by Cargo.

After it, by what they need:

| Group | Languages | Means |
| --- | --- | --- |
| Native code with a C ABI | C++, Swift, Fortran, assembly | A C interface and the linker |
| Native code with a runtime | Go, C# compiled ahead of time | A C library that brings its runtime |
| A runtime in a process of its own | Python, JavaScript, TypeScript | Messages between the two (ADR 0080, ADR 0081) |
| A runtime inside the process | Java, Kotlin, C# | The C interface for embedding each runtime |
| Isolated | WebAssembly | An engine with a C interface |

Generated bindings, projects that mix languages without configuration, shared diagnostics and
debugging across languages also come after it. So do graphical frameworks, including VytraUI.

## Consequences

- The memory model of version 0.5 has to express borrowed and moved foreign values.
- The build system of version 0.9 needs steps that run other tools, with their inputs and
  outputs known, so that it can skip what did not change.
- The first stable version does not wait for any language besides C and Rust.
- The syntax of foreign declarations is left to the ADR of the C ABI. They will belong to the
  low level (ADR 0013).
