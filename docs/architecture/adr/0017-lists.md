# ADR 0017: Lists are values, copied when they change

Status: accepted, 2026-12-22

## Decision

- `[1, 2]` creates a list and `list[int]` is its type. All elements have one type. There is
  one spelling at all levels.
- Assigning, passing or returning a list copies it, as with structs (ADR 0011). The elements
  are copied only when a list changes while something else shares it.
- `items[i]` reads or changes an element. An index out of range panics. In high-level files a
  negative index counts from the end, as in Python. Elsewhere it panics.
- `items.append(x)` is a statement that changes a variable or a part of it. `len(items)`
  gives an `int`. Both are built in until there are methods and a standard library.
- `for x in items` goes through the list as it was before the first round.
- In a high-level file, `items = []` takes its type from a later use in the same function:
  an `append`, an assignment, or a place that wants a certain type. Elsewhere it is written.
- `print` and `string` write a list as a program would, with strings in quotes.
- A struct or enum can contain itself through a list.

## Why

Sharing lists by reference, as Python does, lets a function change the list of its caller
without a sign of it. It would also differ from structs, and allow cycles that reference
counting never frees. Without shared changes there can be no cycles.

## Implementation

- A list is a pointer to a count, a length, a capacity, a description of the element type and
  the elements. It is counted like a string (ADR 0008). All empty lists begin as one constant.
- Before a change, the generated code makes each list on the way the only reference to its
  elements. Reading retains only the element.
- Lists inside lists are freed by a loop, not by recursion, as they nest without limit.
- For `items = []` the checker notes the first use that tells the type and checks the body of
  the function again.
- The indexes of a `+=` or an `append` are evaluated once, before the value. In a plain assignment the value
  comes first, as in Python.

## Consequences

- Code that changes a list many times through a function, as in `items = add(items, x)`,
  copies it on every call, since the caller still holds it. Moving out of a variable that is
  about to be replaced would avoid that, and is left for the MIR.
- Bounds are checked on every access, also where they cannot fail.
- A list keeps the memory it grew to until it is freed.
