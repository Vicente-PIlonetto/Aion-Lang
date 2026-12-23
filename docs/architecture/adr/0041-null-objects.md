# ADR 0041: Objects that can be `null`

Status: accepted and implemented, 2026-12-22.

## Context

The last node of a list has no next one, and a leaf of a tree has no children. Without a way to say so,
classes could not make either, except through a list with at most one element.

## Decision

- `Node?` is the type of a `Node` or of `null`, for classes, at all levels. A `Node` is never `null`.
- A field of such a type is `null` if a call that makes an object leaves it out.
- A `Node` fits where a `Node?` is wanted. A `Node?` is also accepted where a `Node` is wanted, and for its
  fields and methods. If it is `null`, the program ends with a panic that names the place.
- In high-level files, a variable or result without a written type allows `null` if anything gives it
  `null` or a `Node?`. A `Node?` is also a condition, which is true if there is an object.
- `null` of other types is an error. Pointers of the low level keep theirs.

Checking for `null` in the program, so that the compiler knows it cannot be, as in Kotlin, was considered.
It would reject `while node.next != null`, as another function could change the field in between, so it
needs a copy in a variable first. That is a lot to learn before a first linked list works.

## Consequences

- The compiler does not find a missing check. The panic does, when the program runs.
- `Node?` takes no more memory than `Node`.
