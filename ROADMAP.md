# Roadmap

A direction, not a promise. ADRs may refine it.

| Version | Theme | Contents |
| --- | --- | --- |
| **0.1** (in development) | Foundation | Workspace, CLI, lexer, parser, diagnostics, expressions, native Hello World |
| 0.2 | Basic language | Variables, types, function parameters and results, operators, control flow |
| 0.3 | Modules | Namespaces, imports, structs, enums, collections |
| 0.4 | Objects | Classes, interfaces, traits, inheritance, generics |
| 0.5 | Memory | Ownership, borrowing, RAII, `unsafe`, C ABI, linking native libraries |
| 0.6 | Systems | Freestanding, bare metal, inline assembly, experimental kernel in QEMU, first Harpia integration |
| 0.7 | Runtime | Managed memory, threads, async/await |
| 0.8 | Expansion | Metaprogramming, reflection, standard library |
| 0.9 | Ecosystem | Package manager, build system with C and Rust code, tools, LSP, more platforms |
| **First stable** | Stable | Named after its year, as in 27.0 |
| After it | Other languages | Generated bindings, more languages, graphical frameworks |
| Later | Self-hosting | The compiler written in AION |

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
- Real programs written in AION, including the first parts of Harpia.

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
