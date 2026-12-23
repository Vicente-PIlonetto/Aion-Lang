# ADR 0021: Operations on lists

Status: accepted, 2026-12-22

## Decision

- Calls that change a list in a variable: `append`, `insert(position, value)`, `pop()`,
  `pop(position)`, `remove(value)`, `sort()`, `reverse()` and `clear()`. The names and
  meanings are those of Python at every level. `pop` gives the element it removes.
- Calls that only read it: `contains(value)`, and `find(value)`, which gives -1 if the value
  is absent, like `string.find`.
- `items[a..b]` is a new list with the elements from `a` up to `b`, without `b`. Each end is
  optional. High-level files can also write `items[a:b]`.
- At the high level, the ends of a slice and the position of `insert` may be negative or
  outside the list, as in Python. At the other levels that panics, as an index does.
- `==` and `!=` compare lists whose innermost elements are numbers, `bool` or strings.
  `contains`, `find` and `remove` need such elements too.
- `sort` takes numbers and strings. Equal elements keep their order, NaN comes last, and
  strings follow the codes of their characters, so capital letters come before small ones.
- `pop` with nothing to give, and `remove` of an absent value, panic.

## Order of evaluation

- In a call that changes a list, the indexes that lead to the list run first, then the
  arguments. Only then is the list looked up.
- `pop` can change a list in the middle of an expression. What was read before keeps its
  value: in `a[a.pop()]`, `a` is the list as it was before `pop`. Python would use the
  shorter list, because there both are the same object.

## Consequences

- The calls are still built in. They are not methods that a program can define.
- `contains`, `find` and `remove` put the value in a list of one element for the runtime,
  which costs one allocation for each call.
- Structs and enums cannot be compared yet, so lists of them can be neither compared nor
  searched.
