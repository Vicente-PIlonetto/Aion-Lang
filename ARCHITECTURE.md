# Architecture

## Pipeline

    source text
      -> aion-lexer      tokens
      -> aion-parser     syntax tree (aion-ast)
      -> aion-sema       checked program (aion_sema::hir): names resolved, types known
      -> aion-codegen    LLVM IR text
      -> clang           machine code, linked with runtime/aion_rt.c
      -> executable

`aion-driver` runs the stages and `aion-cli` is the command line on top of it.
`aion-diagnostics` holds source files, spans and error rendering for all stages.
Dependencies follow the pipeline; no stage knows about a later one.

Each stage collects as many errors as it can. The next stage runs only if there
were none.

## Rules worth knowing

- **Limits protect the stack.** The parser caps nested blocks, nesting and operators, so
  later stages may recurse over the tree freely.
- **The HIR is valid by construction.** `aion_sema::check` returns a program only
  if it found no error, so code generation has no user errors to report.
- **The runtime interface is written twice**, in `runtime/aion_rt.c` and in the
  prelude of `crates/aion-codegen/src/llvm.rs`.
- **The standard library** is declared in `std/` and defined by the runtime (ADR 0019).
- **The runtime and the library are embedded** in the compiler and built into each executable.

## Planned but absent

- **MIR and ownership analysis** arrive together; see ADR 0005.
- **`aion-source`, `aion-hir`, `aion-mir`, `aion-target`** become crates when there
  is enough to put in them. Source files live in `aion-diagnostics` and the HIR in
  `aion-sema` for now.
- **`libraries/`** (`core`, `alloc`, `std`) needs a place outside the program.
  `core` must not depend on `alloc` or `std`.

## Decisions

- [ADR 0001: textual LLVM IR](docs/architecture/adr/0001-textual-llvm-ir.md)
- [ADR 0002: a line break ends a statement](docs/architecture/adr/0002-statement-termination.md)
- [ADR 0003: integer semantics](docs/architecture/adr/0003-integer-semantics.md)
- [ADR 0004: variables and functions](docs/architecture/adr/0004-variables-and-functions.md)
- [ADR 0005: control flow](docs/architecture/adr/0005-control-flow.md)
- [ADR 0006: `for` and ranges](docs/architecture/adr/0006-for-and-ranges.md)
- [ADR 0007: numeric types](docs/architecture/adr/0007-numeric-types.md)
- [ADR 0008: strings and reference counting](docs/architecture/adr/0008-strings-and-reference-counting.md)
- [ADR 0009: stack overflow](docs/architecture/adr/0009-stack-overflow.md)
- [ADR 0010: modules](docs/architecture/adr/0010-modules.md)
- [ADR 0011: structs](docs/architecture/adr/0011-structs.md)
- [ADR 0012: enums and `match`](docs/architecture/adr/0012-enums-and-match.md)
- [ADR 0013: levels](docs/architecture/adr/0013-levels.md)
- [ADR 0014: other languages, through the C ABI](docs/architecture/adr/0014-interoperability.md), a plan
- [ADR 0015: parameters without types](docs/architecture/adr/0015-untyped-parameters.md)
- [ADR 0016: division at the high level](docs/architecture/adr/0016-high-level-division.md)
- [ADR 0017: lists](docs/architecture/adr/0017-lists.md)
- [ADR 0018: errors](docs/architecture/adr/0018-errors.md)
- [ADR 0019: the standard library](docs/architecture/adr/0019-standard-library.md)
- [ADR 0020: strings below the high level](docs/architecture/adr/0020-strings-below-high.md)
- [ADR 0021: operations on lists](docs/architecture/adr/0021-list-operations.md)
- [ADR 0022: numbers at the low level](docs/architecture/adr/0022-low-level-numbers.md)
- [ADR 0023: manual memory at the low level](docs/architecture/adr/0023-manual-memory.md)
- [ADR 0024: Maps are values that keep the order of their keys](docs/architecture/adr/0024-maps.md)
- [ADR 0025: Parameters can have a default](docs/architecture/adr/0025-default-parameters.md)
- [ADR 0026: Structs and enums can be errors](docs/architecture/adr/0026-types-of-errors.md)
- [ADR 0027: The type of a function before its name, and `private`](docs/architecture/adr/0027-type-before-the-function.md)
- [ADR 0028: Calling C and being called by it](docs/architecture/adr/0028-c-abi.md)
- [ADR 0029: Programs without an operating system](docs/architecture/adr/0029-without-an-operating-system.md)
- [ADR 0030: Several variables at once](docs/architecture/adr/0030-several-variables-at-once.md)
- [ADR 0031: What high-level files take from Python](docs/architecture/adr/0031-closer-to-python.md)
- [ADR 0032: Structs, enums and functions that take types](docs/architecture/adr/0032-types-in-brackets.md)
- [ADR 0033: `any` holds a value of any type](docs/architecture/adr/0033-any.md)
- [ADR 0034: Methods are functions inside a struct or enum](docs/architecture/adr/0034-methods.md)
- [ADR 0035: Types name their interfaces, and values keep their type](docs/architecture/adr/0035-interfaces.md)
- [ADR 0036: Classes make objects that variables share](docs/architecture/adr/0036-classes.md)
- [ADR 0037: `drop` runs before an object is freed](docs/architecture/adr/0037-drop.md)
- [ADR 0038: Loops as in C, bits, and variables without a value](docs/architecture/adr/0038-loops-bits-and-declarations.md)
- [ADR 0039: Values made by choices and loops](docs/architecture/adr/0039-values-made-by-choices-and-loops.md)
- [ADR 0040: Variables outside functions at every level](docs/architecture/adr/0040-variables-outside-functions.md)
- [ADR 0041: Objects that can be `null`](docs/architecture/adr/0041-null-objects.md)
- [ADR 0042: Constructors, access, abstract classes and members of the type](docs/architecture/adr/0042-members-of-types.md)
- [ADR 0043: Tuples](docs/architecture/adr/0043-tuples.md)
- [ADR 0044: Bounds, interfaces that take types, and classes that take types and extend others](docs/architecture/adr/0044-bounds-and-classes-that-take-types.md)
- [ADR 0045: A collector frees objects that lead back to themselves](docs/architecture/adr/0045-objects-that-lead-back-to-themselves.md)
- [ADR 0046: A project is a folder with an `aion.toml`](docs/architecture/adr/0046-projects.md)
- [ADR 0047: Threads get copies, and share only through `Shared` and `Channel`](docs/architecture/adr/0047-threads.md)
- [ADR 0048: The library for time, random numbers, folders, programs and networks](docs/architecture/adr/0048-library.md)
