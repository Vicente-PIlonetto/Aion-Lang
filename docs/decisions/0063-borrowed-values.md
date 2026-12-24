# ADR 0063: Values that are borrowed

Status: accepted

## Context

Objects, lists, maps and strings count what leads to them. A function owned its arguments: the caller added a reference
and the function removed it. A loop did the same for each element. In a loop that calls a method of each object of a
list, this was four changes of a counter per round. They took most of the time, and kept LLVM from
simplifying the loop.

## Decision

The compiler finds the variables that need no reference, as something else keeps the value alive:

- **Parameters** that a function never changes as a whole. The caller holds the value until the call is over.
- **The variable of a loop** through a list that is only used inside the loop. The list holds the element.
- **The list of a loop**, if nothing in the loop can change where it came from.

The caller adds no reference either if one of its variables holds the value during the call. If the way there leads
through an object, as in `node.left`, this only goes for calls that change no object, not even in the functions they
call. Otherwise the caller holds a reference of its own, as before.

A function still owns lists, maps and strings that it uses up or returns, so that `items = add(items, 1)` changes the
list in its place.

Nothing of this is part of the language: programs do the same as before. When an object with a `drop` is freed can be
seen, so programs with such classes only borrow parameters.

Functions that C, a pointer or another thread calls own their arguments, as do those that are exported.

## Alternatives

- **MIR first**, the representation between HIR and LLVM IR that the roadmap plans. These cases need to know what a
  function does with a variable, but not in which order, so HIR is enough. MIR is for what comes next: references
  that end before the function does, and checks that another one makes useless.
- **Leaving it to LLVM.** It cannot remove a pair of changes to a counter, as it does not know that the count never
  gets to zero between them.
- **Asking the programmer**, as Rust does. It would be a rule to learn for a gain that the compiler finds by itself.

## Results

Medians on the computer of `benchmarks/README.md`, the old and the new compiler in turns:

| | Before | Now |
| --- | --- | --- |
| shapes | 206 ms | 23 ms |
| graph | 76 ms | 67 ms |
| trees | 44 ms | 41 ms |

The other programs did not change by more than the runs differ.

## How it is tested

Programs that remove, during a call or a loop, the last other reference to what it uses run with the sanitizers and
with a runtime that counts what was never freed. Other tests look for the counting in the generated code.
