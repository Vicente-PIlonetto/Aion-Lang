# Roadmap

A direction, not a promise. ADRs may refine it.

| Version | Theme | Contents |
| --- | --- | --- |
| **0.1** (in development) | Foundation | Workspace, CLI, lexer, parser, diagnostics, expressions, native Hello World |
| 0.2 | Basic language | Variables, types, function parameters and results, operators, control flow |
| 0.3 | Modules | Namespaces, imports, structs, enums, collections |
| 0.4 | Objects | Classes, interfaces, traits, inheritance, generics |
| 0.5 | Memory | Ownership, borrowing, RAII, `unsafe`, C ABI |
| 0.6 | Systems | Freestanding, bare metal, inline assembly, experimental kernel in QEMU, first Harpia integration |
| 0.7 | Runtime | Managed memory, threads, async/await |
| 0.8 | Expansion | Metaprogramming, reflection, standard library |
| 0.9 | Ecosystem | Package manager, tools, LSP, more platforms |
| 1.0 | Stable | First stable release |
| 2.0 | Self-hosting | The compiler written in AION |

## Platforms

| Target | Status |
| --- | --- |
| x86_64 Linux | Tested, required in CI |
| macOS on Apple silicon | Tests run in CI, not required |
| Everything else | Untested |

## Names

Hermes, Atlas, Argus, Harmonia, Athena and Olympus are provisional names for
future tools. They have not been checked for conflicts.
