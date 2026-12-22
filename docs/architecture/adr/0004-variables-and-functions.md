# ADR 0004: Rules for variables and functions

Status: accepted, 2026-12-22

## Decision

- `let` declares a variable that cannot change and `var` one that can. Both need an
  initial value, so no variable is ever read before it has one.
- Parameters cannot change.
- A name is declared once per function, and exists from the end of its declaration.
- Variables and functions share one set of names, and a variable hides a function of
  the same name.
- Parameter and result types are always written. Variable types are inferred unless
  written.
- A function with a result must reach a `return`. Statements after a `return` are
  checked but not compiled.
- Arguments and operands are evaluated from left to right.
- `main` takes no parameters and returns nothing.

## Consequences

- Signatures can be read, and checked, without looking at function bodies.
- Sharing names leaves room for functions as values.
- Nested blocks will come with control flow, which must then decide whether an inner
  block may reuse an outer name, and what counts as reaching a `return`.
- A `string` is a pointer and a length. Copies share the bytes, which is sound only
  because every string is a constant today. Computed strings need an owner first.
