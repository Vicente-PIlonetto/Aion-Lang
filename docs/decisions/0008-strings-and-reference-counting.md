# ADR 0008: Strings and reference counting

Status: accepted, 2026-12-22

## Decision

- Values whose size is only known at run time are shared by counted references and
  freed when the last one goes away. Strings are the first; lists and classes will
  follow. There is no garbage collector.
- Ownership without counting is planned for 0.5 as an addition for low-level code. It
  will not replace counting.
- Strings are immutable UTF-8. `+` joins two strings, and `==` and `!=` compare their
  bytes. `s += t` makes a new string: other variables keep the old one.
- `"{value}"` interpolates any expression but one of type `void`, written as `print`
  writes it. It must close on the same line. `\{` is a literal brace, and a `}` outside
  an interpolation needs no escape.
- `string(x)` converts a number or a `bool`. Nothing converts to `string` by itself, so
  `"a" + 1` is an error.

## Implementation

- A string is a pointer to a count, its room, a length and the bytes (ADR 0064). Literals are
  constants with a negative count, which are never changed or freed.
- The code generator treats the value of each string expression as a reference of its
  own, to be stored, returned, passed on or released exactly once. Functions own their
  arguments, unless they only read them (ADR 0063).
- Appending to a string with a single reference grows it in place, so building a string
  with `s += part` in a loop takes linear time.

## Consequences

- A variable holds its string until it is assigned again or the function returns, not
  only until its block ends. This changes when memory is freed, not what a program does.
  It must be revisited before destructors exist.
- Copying a string variable costs one increment. Removing needless ones is left for the
  MIR.
- Counts are not atomic. Threads get copies instead of sharing strings (ADR 0047).
- Objects that refer to each other in a cycle would leak. Strings cannot, but classes
  can, so weak references are needed by then.
- A panic frees nothing, as the process ends.
- Programs without a heap, such as kernels, cannot use strings built at run time. The
  freestanding target must reject them.
