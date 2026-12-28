# ADR 0026: Structs and enums can be errors

Status: accepted, 2026-12-22

## Decision

- `throw` and `raise` accept a `string`, or any struct or enum.
- `catch NotFound as error { }`, in high-level files `except NotFound as error:`, handles the
  errors of that type only. A `try` can have several, and the first that fits runs. If none
  does, the error goes on.
- `catch error { }` still handles all errors and has to come last. `error` is then the text of
  the error, and `throw error` passes on the original one, with its type.
- A name alone after `catch` is a type if there is a struct or enum with it, and otherwise
  the variable. A name with a capital letter that is no type is an error of the compiler, since
  a misspelled type would otherwise handle everything.
- `throws` does not list the types. Below the high level, a `try` that handles only some types
  therefore needs a last `catch` or a function with `throws`, except for a `throw` directly in it.
- Structs and enums have a text, such as `NotFound(path: "a.txt")`. `print` and `string` accept
  them too.

## Alternatives

- Exceptions as classes, as in Python, could handle a family of errors at once. They need
  inheritance, planned for 0.6, and can then be one more type of error.
- `Result<T, E>`, as in Rust, needs generics and would be a second way beside `try`.
- Lists of types in `throws`, as in Java, would make each new error change all the functions
  on its way.

## Implementation

- An error is a list with a single element. Its `IsimudElement` already tells how to release and
  write the value, and there is one for each type, so its address is the type of the error.
- Errors of the runtime are texts, put in such a list when the program takes them.

## Consequences

- Each error takes memory, also a constant text. Only failing costs more, not succeeding.
- The text of a struct shows its private fields. Do not keep secrets in an error.
