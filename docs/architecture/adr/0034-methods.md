# ADR 0034: Methods are functions inside a struct or enum

Status: accepted and implemented, 2026-12-22.

## Context

Interfaces and classes need functions that belong to a type. Before them, only lists, maps and
strings had calls such as `x.name()`.

## Decision

- A function inside a struct or enum is a method. Its first parameter is `self`, without a type:
  `fn area(self) -> float:` in high-level files, `fn float area(self) { ... }` below.
- `circle.area()` calls it. Everything else is as in other functions: `public`, defaults, types in
  brackets, `throws` and, at the low level, `unsafe`.
- The methods of `struct Box[T]` know `T`.
- Structs are copied by value, so `self` is a copy and cannot change. A method that changes
  something returns the new value. Classes will be the types with an identity.
- A field and a method of one type cannot have the same name.
- A struct can have methods called `contains` or `insert`. Those of lists and maps stay for lists
  and maps.

## Implementation

- The parser gives methods to the program as functions with an owner, so inference, versions for
  each type and code generation are those of functions.
- The value before the `.` is checked once and then stands for the first argument.
- At the low level, a pointer to a struct works before the `.`, inside `unsafe`, as with fields.
