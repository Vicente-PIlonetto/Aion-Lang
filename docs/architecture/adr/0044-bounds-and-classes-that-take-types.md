# ADR 0044: Bounds, interfaces that take types, and classes that take types and extend others

Status: accepted and implemented, 2026-12-22.

## Context

Structs, enums, classes and functions could take types (ADR 0032), and classes could extend others
(ADR 0036), but not both at once. Interfaces took no types, so nothing could say "a value that can be
compared with others of its own type". A function that needed it reported the error inside its own body.

## Decision

- A class that takes types can extend another and be `abstract`: `class Stack[T](Container[T])`,
  `class Words(Stack[string])` and `class Echo[T](Animal)` are all valid. Calls can still leave the types
  out, also if they only follow from a field or an `init` that is inherited.
- Interfaces take types, as in `interface Comparable[T]`. A type names each interface once, so it cannot be
  both `Comparable[int]` and `Comparable[string]`.
- `fn largest[T: Comparable[T]](items: list[T])` says what `T` has to be: an interface that it has, or a
  class that it is or extends. `T: Named + Comparable[T]` asks for several. The same goes for the types
  that structs, enums, classes and interfaces take, at all levels.
- The compiler checks a bound where the type is given, so the error is at the call and names the bound.

## Why `:` and `+`

`T: Named` is how both Python and Rust write it, and reads like the type of a parameter. `+` is that of
Rust. A comma already separates the types.

## Implementation

- `Base` holds what a class extends, by module and name, without the types. What does not depend on them,
  such as access, replaced methods and abstract ones, is checked with it once. Each version then finds the
  version that it extends.
- The function that finds out which method to call is made for each version of a method that some class
  replaces.
- To find types left out, `Param` leads from the class that is created to the one that declares the field
  or parameter, in both directions.

## Consequences

- A body is still checked for each version and not against its bounds, as in C++. A function can use more of
  `T` than its bounds say, and the error then shows for the types that lack it.
- `int`, `string` and the other built-in types have no interfaces, so they never fit a bound.
- An abstract class that has an interface declares the methods it leaves to others with `abstract fn`.
- If a class that takes types leaves out the types of the parameters of a method, another class cannot
  replace it.
