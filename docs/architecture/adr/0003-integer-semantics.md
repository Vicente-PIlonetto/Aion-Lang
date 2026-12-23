# ADR 0003: `int` is 64 bits and arithmetic errors panic

Status: accepted, 2026-12-22

## Decision

- `int` is a 64-bit signed integer on every target.
- Overflow in `+`, `-`, `*`, `/`, `%` and negation panics. So does dividing an integer by zero. A `float`
  follows IEEE 754 instead: `1.0 / 0.0` is infinity.
- `/` truncates toward zero and `%` takes the sign of the left operand. High-level files
  divide as Python does instead, since ADR 0016.
- A panic flushes standard output, writes `panic: <reason> at <file>:<line>:<column>`
  to standard error and exits with code 101. It does not unwind.

## Consequences

- Behaviour is the same on every platform and in every build mode.
- No arithmetic reaches the cases LLVM leaves undefined.
- Checks cost some speed. Wrapping operations can be added explicitly later.
- Freestanding targets will need their own way to report a panic.
