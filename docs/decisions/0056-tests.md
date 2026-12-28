# ADR 0056: `assert`, and tests that run apart from each other

Status: accepted

## Context

A program needs a way to say what must be true, and a project one to check that it still is. A panic ends a program
([ADR 0003](0003-integer-semantics.md)) and cannot be caught, so tests that share a process would end with the first
one that fails.

## Decision

- `assert(condition)` and `assert(condition, "message")` are built in at all levels. If the condition is false, the
  program panics. The message has the source of the condition and, for a comparison, both values, which are evaluated
  once. The text after it is only evaluated on a failure.
- `assert` stays in release builds. A check that disappears where the program is used gives a false sense of safety.
- As with `type_name`, a program can have a function with this name.
- `const fn` cannot use it yet, and neither can programs without an operating system, which have nowhere to write.
- A test is a function whose name starts with `test_`, without parameters or a result. It can fail with an error, as
  any function. It needs no new syntax, and `isimud run` ignores it.
- `isimud test` compiles each file with tests once, to a program that runs the test whose number it is given. Each test
  is a process of its own, one after the other. What it writes is shown only if it fails.
- A test passes only if it gets to its end, which the program tells with a code of its own. One that ends the program
  with 0 fails.
- The `main` of a file does not run. The statements outside functions of a high-level file do, before each test.
- In a project, the tests are in the source files, where they can use what is private, or in the folder `tests`.
  Imports of both start from the folder of the main file, also for `isimud check` and in editors.

## Consequences

- A test that crashes or runs out of memory does not affect the others, and variables outside functions start anew.
- Starting a process for each test takes longer than calling a function would.
- Tests that use the same file or port do not get in each other's way, as only one runs at a time.
- A test that never ends stops `isimud test` until somebody interrupts it.
- Functions that happen to have names that start with `test_` are taken for tests.
