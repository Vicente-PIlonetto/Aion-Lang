# ADR 0065: Kinds of builds, and programs in parts

Status: accepted

## Context

The whole program went to clang as one file. That is quick for small programs, but a program of 36,000 lines took 5
seconds to build and 54 with `--release`, and as long again after a change of one line. Besides, `--release` was the only
choice for an optimized program.

## Decision

**Units.** If the LLVM IR of a program has more than 2 MiB, `isimud-codegen` divides its text by the files that functions
are in. Each unit has at least 1 MiB of functions and copies of what it needs: constants, types, and declarations of
what is in other units. One clang per processor compiles them. Object files are kept in the cache under a hash of the
text and the options, up to 1 GB.

- Numbers in names start again in each unit. Otherwise a new text in one file would change the names in all others.
- The tables that describe types exist once in the program, as `any` compares their addresses.
- An optimized program in units needs an optimizer that sees all of them, or it would be slower. This is ThinLTO of
  `lld`, which also keeps what did not change. It is used on Linux if `lld` is next to clang, so that both have the same
  version. Elsewhere the program is still compiled as one.

**`--small`** compiles with `-Oz`, and on Linux leaves out the names of functions.

**`isimud profile`** builds the program with counters, runs it and writes `build/<name>.profile`. `isimud build --release
--profile` gives that to clang. Such a program is compiled as one.

## Alternatives

- **Dividing before code is generated**, a module at a time. Generics, types and constants are shared by all modules, so
  each part of the generator would have to know about units. The generator takes a small part of the time.
- **Always dividing.** Starting several clangs is slower than compiling a small program once.
- **`-flto` with the linker of the system.** Whether that works depends on plugins which many systems do not have.

## Results

On the computer of `benchmarks/README.md`, medians of a generated program with 60 files and 36,000 lines, for 4 builds
of each kind, or 2 with `--release`:

| | As one | In units | After a change of one file |
| --- | --- | --- | --- |
| `isimud build` | 5.1 s | 2.5 s | 1.5 s |
| `isimud build --release` | 54.1 s | 18.2 s | 4.2 s |

Time and size of the benchmarks, medians of 15 runs in turns:

| | `--release` | `--small` | with a profile |
| --- | --- | --- | --- |
| fib | 40.3 ms, 16 K | 39.9 ms, 14 K | 38.5 ms, 16 K |
| sieve | 18.5 ms, 22 K | 18.9 ms, 18 K | 18.6 ms, 22 K |
| matrix | 9.1 ms, 22 K | 8.9 ms, 18 K | 9.1 ms, 22 K |
| nbody | 44.1 ms, 22 K | 41.6 ms, 22 K | 39.2 ms, 22 K |
| sort | 49.3 ms, 22 K | 47.9 ms, 18 K | 48.7 ms, 22 K |
| maps | 34.8 ms, 27 K | 41.3 ms, 22 K | 35.1 ms, 34 K |
| text | 42.3 ms, 31 K | 44.2 ms, 22 K | 40.7 ms, 39 K |
| graph | 64.8 ms, 22 K | 65.4 ms, 18 K | 63.1 ms, 22 K |
| shapes | 25.5 ms, 22 K | 25.5 ms, 18 K | 23.1 ms, 22 K |
| files | 33.3 ms, 27 K | 33.0 ms, 22 K | 31.5 ms, 27 K |
| trees | 43.2 ms, 22 K | 47.0 ms, 18 K | 42.3 ms, 22 K |

These profiles come from the same run that is measured, which is the best case.

## How it is tested

The CI runs all tests once more with every program in units.
