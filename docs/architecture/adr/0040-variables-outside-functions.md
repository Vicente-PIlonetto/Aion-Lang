# ADR 0040: Variables outside functions at every level

Status: accepted and implemented, 2026-12-22.

## Context

Low-level files had variables outside functions, for interrupts (ADR 0029). High-level files had
statements outside functions, whose variables no function could see, and medium-level files had neither.
Memoization, counters and settings need them.

## Decision

- Medium: `let` and `var` outside functions, with any value. A variable of a function can have the same
  name and hides it.
- High: what gets a value outside functions, and outside blocks such as `if`, is there for all functions
  of the file. As in Python, a function that assigns to the name has a variable of its own, in all of its
  body, unless it says `global name`. Changing a part, as in `memo[n] = x`, needs no `global`.
- Low: as before. Values are known while compiling, and a `var` needs `unsafe`.
- Files that are not the main one can have `name = value` outside functions, but no other statements.
- Files get their values after those they import, before `main` runs. A shared library does so when it is
  loaded.
- Only the functions of the same file see them.

A program that could use one before it has a value is rejected: the compiler follows the calls that run
before that point. `global` is a word like others where no name follows, so it is not reserved.

## Consequences

- The check ignores conditions. It can reject a call that would never use the variable that early.
- They are released when the program ends, in the opposite order. A `drop` runs that late too, so it can
  only use those that need no memory of their own, such as numbers.
- A program without an operating system cannot have those of medium- and high-level files, since nothing
  would run before its first function.
- One that no function uses stays a variable of the code that runs first.
- A function that runs in another thread can only use those that never change, or a `Shared` or `Channel`
  (ADR 0047).
