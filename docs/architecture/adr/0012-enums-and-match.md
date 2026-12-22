# ADR 0012: Enums hold values, and `match` covers every case

Status: accepted, 2026-12-22

## Decision

- An enum is a type with a fixed list of variants, each with values of its own or none:
  `enum Shape { Circle(radius: float), Empty }`.
- `Shape.Circle(1.5)` creates one, with the values in order, as in a function call.
  `Shape.Empty` takes no parentheses. Values have names to explain them, but only `match`
  reaches them, and it gives them names by position.
- Enums are values, like structs (ADR 0011). They are copied, cannot contain themselves, and
  hold at most 1000 values, counting those of all variants.
- `public enum` makes all its variants public.
- `match` runs the first case with a pattern for the value. It works on enums, integers,
  `bool` and `string`.
  - A pattern is a variant, written without the name of the enum, or a literal.
  - `Circle(r)` names the values of a variant and `_` skips one. The names are copies that
    cannot change.
  - Several patterns can share a case, as in `1, 2 =>`, if they name no values.
  - After `=>` comes a block or a single statement.
- Every value must have a case. Enums and `bool` can list them all; anything else needs an
  `else`, which comes last.
- `match` is a statement, as `if` is (ADR 0005). A function may end with a `match` if every
  case returns.
- A module and an enum cannot go by the same name in a file, since `a.b` could mean either.
- Enums cannot be compared or printed yet.

## Implementation

Type checking turns an enum into a struct with the number of the variant and the values of
all variants, side by side. Values of other variants are zero. `match` becomes a chain of
comparisons. The code generator needs nothing new to copy enums and to count the strings in
them.

## Consequences

- Adding a variant makes the compiler point at each `match` that must handle it, except
  those with an `else`.
- An enum takes the space of all its variants together, not only of the largest one. They
  can share space later without changing the language.
- A long `match` takes time in proportion to its cases until executables are optimized.
- Recursive types, such as trees, need a way to refer to a value instead of holding it.
- `Option` and `Result` can be ordinary enums once there are generics.
