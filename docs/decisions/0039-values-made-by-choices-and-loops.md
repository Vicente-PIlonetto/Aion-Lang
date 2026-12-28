# ADR 0039: Values made by choices and loops

Status: accepted and implemented, 2026-12-22.

## Context

Common algorithms, written as in Python, showed what high-level files still lacked. Most of them make a
list with a loop inside the brackets, choose between two values, or call `max` or `sorted`.

## Decision

At all levels:

- `a if condition else b` gives one of two values and evaluates only that one.
- `[f(x) for x in items if condition]` makes a list, and `{k: v for ...}` a map. There can be several
  `for`, one inside the other. The variables exist only inside.
- `text[i]`, `text[a..b]`, `len(text)`, `for letter in text`, and `<` between texts. Positions count
  characters. Texts sort by the numbers of their characters in Unicode.

At the high and medium levels, `a ** b` is a power. At the low level `**` follows two pointers.

Only at the high level, as in Python:

- `0 <= x < 10`, which evaluates `x` once.
- Numbers, texts, lists and maps as conditions: zero and empty are false. `and` and `or` still give a
  `bool`, unlike in Python.
- `int` and `float` mix in operators, and an `int` becomes a `float` where one is wanted.
- `[0] * 3`, `items[::2]`, `items[::-1]`, and `println(a, b)` with spaces between the values.
- `abs`, `chr`, `list`, `max`, `min`, `ord`, `reversed`, `round`, `sorted` and `sum`, and `enumerate` and
  `zip` for a `for`. A function of the program with one of these names comes first.

The functions are written in Isimud, in `library/std/builtins.imud`, with generics. The compiler loads that file
only for programs that seem to use it, and no program can import it.

## Consequences

- The checked program has expressions that run statements first (`Do`), which these forms share.
- The error of `max([])` names a place in the library, not the call. Errors do not know their callers.
- `text[i]` counts the characters before `i`, so a loop over the positions of a long text is slow.
  `for letter in text` is not.
