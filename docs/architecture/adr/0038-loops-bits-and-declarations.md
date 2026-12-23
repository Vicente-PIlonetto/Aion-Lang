# ADR 0038: Loops as in C, bits, and variables without a value

Status: accepted and implemented, 2026-12-22.

## Context

Someone who knows C could not write Fibonacci at the low level. The `for` of C, a variable declared
before it gets a value, and a function declared before it is defined were all errors.

## Decision

- `for first; condition; step { }` works as in C, with a `:` for its block at the high level. Each part can be left out, the first
  and the last can have several statements with commas between them, and parentheses are allowed.
  A variable declared in the first part ends with the loop.
- `i++` and `i--` are statements and give no value, so there is no question of when they change it.
- `& | ^ ~ << >>` work on integers at all levels. They bind tighter than comparisons, as in Python and
  Rust and unlike in C, so `x & 1 == 0` means what it seems to. Shifting by a negative number, or by as
  many bits as the number has, is a panic. `<<` drops the bits that leave the number.
- `var x: T` has no value. Reading it is an error unless every way there gave it one. Taking its address
  counts as giving it one, as `scanf` does, and it is zero until then.
- `fn i32 f(n: i32);` may come before the function, but nothing needs it. Both must agree.
- In high-level files, an integer becomes the type of integer that a function wants. Two kinds of
  integer in one operation become `int`.

## Change of 2026-12-23

The `for` of C, `i++` and `i--` were first left out of high-level files, which had `range`. People who know C wrote
them there too, and nothing else that they could mean is in the way, so they now work at all levels. In high-level
files `i = 0` declares the variable, and commas separate statements in this `for` instead of making a tuple.

## Consequences

- `a--b` still subtracts `-b`: `--` is only read as one operator if nothing follows it.
- An import does what a header does in C, so there is no separate kind of file for declarations.
