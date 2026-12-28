# ADR 0043: Tuples

Status: accepted and implemented, 2026-12-22.

## Context

Writing known algorithms in Isimud showed what was missing. The most common need was a function with two
results, such as the smallest and largest value, and lists of pairs, such as the edges of a graph sorted
by their cost. A struct for each of them is a lot to write.

## Decision

- `(1, "a")` has the type `(int, string)`. A tuple has from 2 to 16 values.
- High-level files can leave out the parentheses, as in Python: `return a, b`, `t = 1, 2`, `a, b = f()`.
  The others write `let (a, b) = f()`, and with types at the low level: `let (a: i32, b: i32) = f()`.
  `a, b = f()` gives new values to variables at any level.
- `t[0]` reads a value. The number has to be written there, since each value has its own type. A wrong one
  is an error of the compiler.
- `for (a, b) in items` takes each apart, also inside another pattern. High-level files can write
  `for a, b in items`. Below, two names without parentheses are still the position and the element.
- `<` and `sort` compare the first values, then the next ones if those are equal.
- The compiler makes a struct without a name for each combination of types, so copying, releasing,
  equality and text come from what structs already have.

## Consequences

- A tuple is a value and is copied like a struct. Unlike in Python, `t[0] = 5` works on a variable.
- Tuples of integers, `bool`, `string` and such tuples can be the keys of maps. The runtime gets the place
  and size of each part, since the bytes between them can differ. `m[a, b]` is not one, so it needs
  parentheses.
- Pointers to functions at the low level cannot name a tuple as the result, since `fn (A, B)` already
  means two parameters.
