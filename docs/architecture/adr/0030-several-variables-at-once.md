# ADR 0030: Several variables at once

Status: accepted and implemented, 2026-12-22.

## Context

Programs often change variables that depend on each other, as in `a, b = b, a + b`. Without a form
for it, they need a variable that only keeps an old value.

## Decision

High-level files can give values to several variables in one assignment, as in Python:

```python
a, b = 0, 1
a, b = b, a + b
items[i], items[j] = items[j], items[i]
```

- All values are evaluated first, from left to right. Then each is stored, also from left to right,
  and the indexes of a place are evaluated just before it is stored. If a value ends with an
  error, no variable changes.
- There must be as many values as variables. A variable can only be there once.
- Operators such as `+=` do not work with several variables.
- The other levels do not have it. There, each variable has a declaration of its own.

## Consequences

- There are no tuples: `return a, b` and `a, b = f()` are errors. A function that returns several
  values returns a struct.
