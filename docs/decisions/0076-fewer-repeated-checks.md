# ADR 0076: Fewer repeated checks of lists

Status: accepted

## Context

A comparison with other languages showed `nbody` at the high level with 1.8 times the time of C, and at the low level
with 1.2. The program moves planets, which are structs of `float` in a list. For each pair, it changes six fields:

    bodies[i].vx -= dx * bodies[j].mass * force

Each such line checks that both positions exist, and that nothing shares the list. LLVM could not leave out any of the
repetitions. For all it knew, writing a `float` to the list could change the length and the count of references, which
are in the same block of memory.

## Decision

- **Every access says which kind of memory it is for**: the start of a list, map or object, or a value. LLVM calls
  this TBAA. The two are never the same memory, as nothing in the language leads to the start of a list.
- **The compiler writes the check that nothing shares a list**, `@isimud.own`, instead of calling the runtime for it. After
  it, the count is 1 and the length is what it was, whichever way was taken, and LLVM can see so.

The runtime does not say what its accesses are for, and neither does C, so LLVM takes those to be for either. Values of
different types are not told apart: programs at the low level may look at the same memory as two types.

Nothing changes in what programs do. Checks are only left out where they would find the same again.

## Alternatives

- **Leaving out checks in the compiler**, on the MIR. It would have to know everything that can change a list, which LLVM
  already works out.
- **A kind for each type of value**, as C has. It would make it an error to read memory as another type, a rule that
  is hard to know and to check.
- **The kinds that clang gives to the runtime**, so that LLVM could tell those apart too. The runtime reads elements as
  other types than the program wrote them, so this could give wrong results.

## Results

Medians of 15 runs, the old and the new compiler in turns:

| | Before | Now |
| --- | --- | --- |
| nbody, high | 43 ms | 34 ms |

The other programs of `benchmarks` changed by at most 4%, no more than the runs differ.

## Limits

What the same comparison showed, and this does not change:

- `maps` takes 1.6 times the time of Rust. Maps keep the order in which keys came, so that finding one reads two places
  in memory instead of one (ADR 0062).
- `fib` takes twice the time of C, which turns one of the two calls into a loop. The check for overflow does not allow
  that. Rust with the same check takes no less time than Isimud.
- `graph` mostly waits for memory. A list has 32 bytes before its elements.
