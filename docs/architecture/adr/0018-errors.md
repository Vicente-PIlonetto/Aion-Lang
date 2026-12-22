# ADR 0018: Errors are values that functions return

Status: accepted, 2026-12-22

## Decision

- `throw "text"` ends a function with an error, and `try { } catch error { }` handles one.
  High-level files write `raise` and `except`, as Python does.
- An error is a `string` for now. The name after `catch` can be left out.
- A function that can fail says so in medium and low files, with `throws` after its result:
  `fn read(name: string) -> string throws {`. Calling it outside a `try`, in a function
  without `throws`, is an error of the compiler.
- In high-level files the compiler finds out which functions can fail, and `throws` is not
  written. Other files that call them must handle the error or declare it.
- An error that reaches the end of `main` stops the program. It prints the error and where
  it was raised, and the exit code is 101, as for a panic.
- Panics are not errors. `try` does not handle an index out of range, an overflow or a
  division by zero, which in Python it could.

- The block of `finally` runs however its `try` ends. `return`, `break` and `continue` cannot
  leave it, since they would hide the error or result that waits. In Python they can, which
  it now warns about. An error in it replaces the one that waits.

## Implementation

- A function that can fail returns its result together with a pointer to the error, which is
  null if there is none. The caller checks it after the call and goes to its handler or
  returns the error. There is no unwinding and no table, so nothing is needed from the
  system.
- An error can leave an expression halfway, as in `a + f()`. The code generator keeps the
  values that wait for the rest in `waiting` and releases them on that way out.
- Which functions can fail is found after all bodies are checked (`check/errors.rs`), by
  following the calls backwards. Calls inside the body of a `try` do not count.
- The place of the last `throw` is kept in one variable of the runtime. No code of the
  program runs between it and the end of `main`. Threads will need one each.

- There is one copy of the block of a `finally`. Each way out of its `try` stores a number and
  jumps there, and a comparison after the block goes on with that way out. Copies would grow
  exponentially when they are nested.

## Why

- The low level is meant for systems without a runtime. Unwinding would need one, and
  ADR 0014 does not let it cross into other languages.
- Panics are mistakes of the program. Handling them would hide mistakes, and each of the
  many places that can panic would need a way out.
- `throws` shows at medium and low which functions can fail. At high it would be work
  that the compiler can do.

## Consequences

- A call that can fail costs a comparison, also when it succeeds.
- Adding a `raise` to a high-level function can break medium and low files that call it.
- The code after `catch` counts as reachable even if nothing in the `try` can fail, since that
  is known only later. A function may then need a `return` that never runs.
- A type of its own for each error and a shorter way to pass an error on are left for later. A string does not tell apart kinds of errors except by its text.
