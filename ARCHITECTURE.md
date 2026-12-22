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
- [ADR 0023: manual memory at the low level (proposed)](docs/architecture/adr/0023-manual-memory.md)
