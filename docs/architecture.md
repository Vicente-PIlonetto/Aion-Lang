# Architecture

## Pipeline

    source text
      -> isimud-lexer      tokens
      -> isimud-parser     syntax tree (isimud-ast)
      -> isimud-sema       checked program (isimud_sema::hir): names resolved, types known
      -> isimud-mir        blocks and paths, only to check what is done with memory
      -> isimud-codegen    LLVM IR text, from the checked program
      -> clang           machine code, linked with library/runtime/isimud_rt.c
      -> executable

`isimud-driver` runs the stages and `isimud-cli` is the command line on top of it. `isimud-format` writes source text with
the usual spaces, and needs only the tokens. `isimud-server` answers editors with what `isimud-driver` finds.
`isimud-convert` writes a file at another level, with the types that `isimud-sema` found (ADR 0077).
`isimud-packages` reads `isimud.toml`, finds the packages of a project and builds its C and Rust code. The compiler only
gets where imports lead and what to link.
`isimud-diagnostics` holds source files, spans and error rendering for all stages.
Dependencies follow the pipeline; no stage knows about a later one.

Each stage collects as many errors as it can. The next stage runs only if there
were none.

## Folders

| Folder | What it has |
| --- | --- |
| `crates/` | The compiler, a crate for each stage |
| `library/std/` | The standard library, in Isimud |
| `library/runtime/` | The runtime, in C, that every program is linked with |
| `docs/` | This page, the roadmap, the grammar and the decisions |
| `site/` | The documentation for who uses Isimud, and the script that builds and tests it |
| `examples/` | Programs of each level, algorithms, a program in several files, and kernels |
| `editors/` | The VS Code extension |
| `fuzz/` | The fuzzer of the compiler |
| `scripts/` | `test/` checks what `cargo test` does not, and `generate/` makes icons, images and tables |
| `assets/` | The brand |

## Rules worth knowing

- **Limits protect the stack.** The parser caps nested blocks, nesting and operators, so
  later stages may recurse over the tree freely.
- **The HIR is valid by construction.** `isimud_sema::check` returns a program only
  if it found no error, so code generation has no user errors to report.
- **Certain mistakes are errors, and others warnings.** `isimud-mir` follows every path of a function. Only what is wrong
  on all of them may stop a build. `scripts/test/pointer-paths.py` compares it with runs of random functions.
- **Editors ask the checker.** It notes what each name means where it resolves it
  (`check/uses.rs`), so a new way to resolve a name has to note it too (ADR 0058).
- **The runtime interface is written twice**, in `library/runtime/isimud_rt.c` and in the
  prelude of `crates/isimud-codegen/src/llvm.rs`. A test compares both.
- **The standard library** is declared in `library/std/` and defined by the runtime (ADR 0019).
- **Large programs are divided after the IR is made.** `units.rs` in `isimud-codegen` splits the text by the files that
  functions are in, so it has to know each kind of thing that the generator writes outside functions. Setting
  `ISIMUD_UNIT_SIZE=1` divides every program, as a job of the CI does (ADR 0065).
- **The runtime and the library are embedded** in the compiler and built into each executable.

## Planned but absent

- **Making code from the MIR.** `isimud-mir` only checks what is done with memory, owners and loans (ADR 0074).
- **`isimud-source`, `isimud-hir`, `isimud-target`** become crates when there
  is enough to put in them. Source files live in `isimud-diagnostics` and the HIR in
  `isimud-sema` for now.
- **`core` and `alloc`**, parts of the library that need less than `std`, have no place yet.

## Decisions

- [ADR 0001: textual LLVM IR](decisions/0001-textual-llvm-ir.md)
- [ADR 0002: a line break ends a statement](decisions/0002-statement-termination.md)
- [ADR 0003: integer semantics](decisions/0003-integer-semantics.md)
- [ADR 0004: variables and functions](decisions/0004-variables-and-functions.md)
- [ADR 0005: control flow](decisions/0005-control-flow.md)
- [ADR 0006: `for` and ranges](decisions/0006-for-and-ranges.md)
- [ADR 0007: numeric types](decisions/0007-numeric-types.md)
- [ADR 0008: strings and reference counting](decisions/0008-strings-and-reference-counting.md)
- [ADR 0009: stack overflow](decisions/0009-stack-overflow.md)
- [ADR 0010: modules](decisions/0010-modules.md)
- [ADR 0011: structs](decisions/0011-structs.md)
- [ADR 0012: enums and `match`](decisions/0012-enums-and-match.md)
- [ADR 0013: levels](decisions/0013-levels.md)
- [ADR 0014: other languages, through the C ABI](decisions/0014-interoperability.md), a plan
- [ADR 0015: parameters without types](decisions/0015-untyped-parameters.md)
- [ADR 0016: division at the high level](decisions/0016-high-level-division.md)
- [ADR 0017: lists](decisions/0017-lists.md)
- [ADR 0018: errors](decisions/0018-errors.md)
- [ADR 0019: the standard library](decisions/0019-standard-library.md)
- [ADR 0020: strings below the high level](decisions/0020-strings-below-high.md)
- [ADR 0021: operations on lists](decisions/0021-list-operations.md)
- [ADR 0022: numbers at the low level](decisions/0022-low-level-numbers.md)
- [ADR 0023: manual memory at the low level](decisions/0023-manual-memory.md)
- [ADR 0024: Maps are values that keep the order of their keys](decisions/0024-maps.md)
- [ADR 0025: Parameters can have a default](decisions/0025-default-parameters.md)
- [ADR 0026: Structs and enums can be errors](decisions/0026-types-of-errors.md)
- [ADR 0027: The type of a function before its name, and `private`](decisions/0027-type-before-the-function.md)
- [ADR 0028: Calling C and being called by it](decisions/0028-c-abi.md)
- [ADR 0029: Programs without an operating system](decisions/0029-without-an-operating-system.md)
- [ADR 0030: Several variables at once](decisions/0030-several-variables-at-once.md)
- [ADR 0031: What high-level files take from Python](decisions/0031-closer-to-python.md)
- [ADR 0032: Structs, enums and functions that take types](decisions/0032-types-in-brackets.md)
- [ADR 0033: `any` holds a value of any type](decisions/0033-any.md)
- [ADR 0034: Methods are functions inside a struct or enum](decisions/0034-methods.md)
- [ADR 0035: Types name their interfaces, and values keep their type](decisions/0035-interfaces.md)
- [ADR 0036: Classes make objects that variables share](decisions/0036-classes.md)
- [ADR 0037: `drop` runs before an object is freed](decisions/0037-drop.md)
- [ADR 0038: Loops as in C, bits, and variables without a value](decisions/0038-loops-bits-and-declarations.md)
- [ADR 0039: Values made by choices and loops](decisions/0039-values-made-by-choices-and-loops.md)
- [ADR 0040: Variables outside functions at every level](decisions/0040-variables-outside-functions.md)
- [ADR 0041: Objects that can be `null`](decisions/0041-null-objects.md)
- [ADR 0042: Constructors, access, abstract classes and members of the type](decisions/0042-members-of-types.md)
- [ADR 0043: Tuples](decisions/0043-tuples.md)
- [ADR 0044: Bounds, interfaces that take types, and classes that take types and extend others](decisions/0044-bounds-and-classes-that-take-types.md)
- [ADR 0045: A collector frees objects that lead back to themselves](decisions/0045-objects-that-lead-back-to-themselves.md)
- [ADR 0046: A project is a folder with an `isimud.toml`](decisions/0046-projects.md)
- [ADR 0047: Threads get copies, and share only through `Shared` and `Channel`](decisions/0047-threads.md)
- [ADR 0048: The library for time, random numbers, folders, programs and networks](decisions/0048-library.md)
- [ADR 0049: How the compiler and the runtime are checked](decisions/0049-reliability.md)
- [ADR 0050: Release builds, a runtime that is kept, and values that move](decisions/0050-performance.md)
- [ADR 0051: Values that are only looked at, memory that is used again, and maps with part of the hash](decisions/0051-objects-and-maps.md)
- [ADR 0052: `switch`, `do`, labels and conditions in cases](decisions/0052-switch-and-loops.md)
- [ADR 0053: Constants, and code that runs while compiling](decisions/0053-constants-and-code-that-runs-while-compiling.md)
- [ADR 0054: Reflection while compiling](decisions/0054-reflection.md)
- [ADR 0055: Encrypted connections and `https`](decisions/0055-encrypted-connections.md)
- [ADR 0056: `assert`, and tests that run apart from each other](decisions/0056-tests.md)
- [ADR 0057: A formatter that only changes the space between tokens](decisions/0057-formatter.md)
- [ADR 0058: A language server that asks the checker](decisions/0058-language-server.md)
- [ADR 0059: Packages, and the C and Rust code of a project](decisions/0059-packages.md)
- [ADR 0060: Information for debuggers](decisions/0060-debuggers.md)
- [ADR 0061: Releases](decisions/0061-releases.md)
- [ADR 0062: Faster maps](decisions/0062-faster-maps.md)
- [ADR 0063: Values that are borrowed](decisions/0063-borrowed-values.md)
- [ADR 0064: Strings with a smaller header](decisions/0064-strings-with-a-smaller-header.md)
- [ADR 0065: Kinds of builds, and programs in parts](decisions/0065-kinds-of-builds.md)
- [ADR 0066: The system](decisions/0066-the-system.md)
- [ADR 0067: Exact decimals](decisions/0067-exact-decimals.md)
- [ADR 0068: Names of arguments, and building structs](decisions/0068-names-of-arguments-and-build.md)
- [ADR 0069: Databases](decisions/0069-databases.md)
- [ADR 0070: Reserved words in other languages](decisions/0070-reserved-words-in-other-languages.md)
- [ADR 0071: Messages in other languages](decisions/0071-messages-in-other-languages.md)
- [ADR 0072: Functions as values](decisions/0072-functions-as-values.md)
- [ADR 0073: Declarations from C headers](decisions/0073-c-headers.md)
- [ADR 0074: Memory with an owner, and the MIR that checks it](decisions/0074-ownership.md)
- [ADR 0075: `char`, one character by itself](decisions/0075-char.md)
- [ADR 0076: Fewer repeated checks of lists](decisions/0076-fewer-repeated-checks.md)
- [ADR 0077: Writing a file at another level](decisions/0077-another-level.md)
- [ADR 0078: One search to change a value in a map](decisions/0078-one-search-in-maps.md)
- [ADR 0079: What only one system has, and the shell](decisions/0079-modules-of-each-system.md)
- [ADR 0080: Python, in a process of its own](decisions/0080-python.md)
- [ADR 0081: JavaScript and TypeScript, in a process of their own](decisions/0081-javascript.md)
- [ADR 0082: Packages of pip and npm in a project](decisions/0082-packages-of-other-languages.md)
- [ADR 0083: Windows with Vytra UI, drawn by the browser of the system](decisions/0083-windows-with-vytra-ui.md)
- [ADR 0084: The language is called Isimud](decisions/0084-isimud.md)
