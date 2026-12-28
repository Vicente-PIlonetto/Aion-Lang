# ADR 0050: Release builds, a runtime that is kept, and values that move

Status: accepted, 2026-12-23

## Context

[Benchmarks](https://github.com/Vicente-PIlonetto/Isimud/blob/main/benchmarks/README.md) against C, Rust, Go and Python showed where time went: programs were
never optimized, clang compiled the runtime again for each of them, and a list that went to a function and came
back was copied each time. Sorting half a million numbers with such a function did not end in a minute.

## Decision

- **`--release`** for `build` and `run` compiles with `-O2`. `-O3` was measured too and gave nothing. All checks
  stay: overflow, indexes, `null`, the end of the stack.
- **The runtime is joined with the program** in a release, before LLVM optimizes both as one, with
  `-mlink-builtin-bitcode` of clang. This does what optimization across files (LTO) would, but needs no linker
  that knows LLVM, which many systems lack. It also compiles faster, as only the parts in use are compiled.
- **The compiled runtime is kept** in a folder of the user. Its name comes from a hash of its source, the options,
  the file of clang with its size and time, and the variables that change how clang works. With `ISIMUD_CLANG`
  nothing is kept, as that can be a script that does anything. `ISIMUD_CACHE` chooses another folder.
- **Values move** out of a variable that nothing reads afterwards: when it is returned, when only one place outside
  loops reads it, and in `items = change(items)`. The list then has one owner and is changed in place.
  - Not if the function can end with an error, as the variable keeps its value then.
  - Not for variables outside functions, which others can read, or that a pointer leads to.
  - Except when returned, not for values that can have objects. Their `drop` would run earlier.
- **A call at the end of a function stays a call.** LLVM would make a loop of it, and a recursion without end would
  go on forever instead of ending with `stack overflow`.
- **Maps** remember the last position that was found, in any map, and look there first. Keys of a map are unique, so
  an entry with the right key is the right one. Their tables have 32 bits for each place, which limits a map to
  2^31 entries.
- **CI** runs the tests of programs with `--release` too, and fails if a benchmark takes much longer than the same
  program in Rust on the same machine. Comparing with times from another machine would say little.

## Consequences

- A release leaves out memory that is asked for and never used, as C and Rust do. Asking for too much of it only
  panics if the program uses it.
- Files of old versions stay in the cache, about 200 KB each. The folder can be deleted at any time.
- What is left, by how much it costs: checking the stack at each call, counting references of objects, and looking
  for keys in maps. The first two need an analysis of the whole program, for which a representation between HIR and
  LLVM IR would be the place.
- Not done yet: builds for size, optimization by profile (PGO), and compiling only the files that changed.
