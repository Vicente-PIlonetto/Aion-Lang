# ADR 0031: What high-level files take from Python

Status: accepted and implemented, 2026-12-22.

## Context

The high level has to be easy to write. People who know Python type `range(n)`, `str(x)`,
`" ".join(items)` and text in single quotes without thinking, and each was an error.

## Decision

Only high-level files have these:

- `for i in range(end)`, `range(start, end)` and `range(start, end, step)`. They count without
  making a list. `0..end` stays, and means the same as the first. Elsewhere `range` is an error
  that says so. A step of 0 is an error, or a panic if it is only known when the program runs.
- `str(x)` is another name for `string(x)`.
- `'text'` is the same as `"text"`, with `{ }` too. Each can hold the quote of the other.
- Strings have the functions of `std.string` as methods, with the names they have there and
  without an import. `join` belongs to the separator, as in Python.

A function of the program called `range` or `str` comes before these.

## Consequences

- Names of Python that differ, such as `strip`, are not a second name for the same function. The
  error tells the name to use.
- The compiler loads `std.string` for files that seem to call such a method, so the others do
  not pay for it.
- The arguments of `join` are evaluated before its separator.
