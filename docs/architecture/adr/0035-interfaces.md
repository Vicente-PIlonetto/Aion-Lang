# ADR 0035: Types name their interfaces, and values keep their type

Status: accepted and implemented, 2026-12-22.

## Context

Some code works with any type that has certain methods, such as a list of different shapes. Generics
make a version for each type, so they cannot mix types in one list.

## Decision

- `interface Shape` has methods without a body. All levels have it.
- A struct or enum names its interfaces: `struct Circle(Shape)`. Having the same methods by chance is
  not enough. The compiler checks at the declaration that all methods are there, with the same types.
- A `Circle` fits where a `Shape` is wanted: variables, parameters, results, fields and elements.
- In high-level files the methods of the type can leave out their types, as in any function. Those of
  the interface cannot leave out the types of parameters, and without a result type give no value.
- `match` finds out the type inside, as with `any`, and needs an `else`.
- Below the high level, a method can only fail if that of the interface says `throws`.
- There is no word `trait`, as it would mean the same.

## Implementation

- A value of an interface is kept as an `any` (ADR 0033).
- Each method of an interface is a function that compares the type of the value with those that became
  values of the interface somewhere in the program, and calls the method of the right one. This needs
  no tables, and unused types cost nothing. The time of a call grows with the number of types.

## Consequences

- Programs without an operating system cannot use interfaces yet, as values need memory from the
  runtime.
- Interfaces extend no other interface and have no bodies yet. Both are rejected. Since ADR 0044 they take
  types.
