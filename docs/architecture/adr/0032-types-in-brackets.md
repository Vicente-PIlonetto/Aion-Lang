# ADR 0032: Structs, enums and functions that take types

Status: accepted and implemented, 2026-12-22.

## Context

Only high-level functions could work with values of any type, by leaving out the types of their
parameters (ADR 0015). Structs and enums could not, nor could functions of the other levels.

## Decision

- The names of the types go in brackets after the name, at all levels: `struct Box[T]`,
  `enum Maybe[T]`, `fn first[T](items: list[T]) -> T`, and `fn T first[T](items: list[T])` below
  the high level. Types are given the same way: `Box[int]`, `first[int](items)`.
- Calls may leave the types out. They come from the values. Literals decide last, so that
  `Box(value: 5)` can be a `Box[u8]` where one is wanted. What the values do not tell comes from
  the place of the call, as in `m: Maybe[int] = Maybe.None`. If nothing does, it is an error.
- Each combination of types makes a version, checked and compiled like code with those types
  written, as in ADR 0015. An error in a version is shown once, with what each name stands for.
- What does not depend on the types is checked even if nothing uses it.
- There can be 1000 versions of each, and a type can have 1000 names in it. Types that need each
  other without end are an error.

## Why brackets

- `list[int]` and `map[string, int]` already have them, so there is one form to learn.
- `f(a < b, c > d)` could be a comparison or a call with types. Brackets are also those of an
  index, but there the name decides: `Box[int]` is a type because `Box` is, and a variable of the
  same name hides it.

`memory.alloc::<u8>(4)` stays valid, next to `memory.alloc[u8](4)`.

## Consequences

- An error that depends on the types only shows once something uses them, also that a struct
  contains itself. Traits can later say what a type has to offer.
- Functions with types have no name for C.
- In an expression, a pointer to a type in brackets, as in `Maybe[*u8].None`, is told apart from
  an index by the name before the brackets.
