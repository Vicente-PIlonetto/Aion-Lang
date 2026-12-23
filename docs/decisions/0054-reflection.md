# ADR 0054: Reflection while compiling

Status: accepted

## Context

Writing a value as JSON, comparing two objects field by field, or printing one for debugging needs the names and
values of its fields. Without help from the language, each type repeats this by hand, and a new field is easily
forgotten.

## Decision

- `for field in fields(value)` goes through the fields of a struct or an object of a class. `field.name` is the name as
  text, and `field.value` the value with its own type. The body is checked and compiled once for each field, in the
  same way as a function gets one version for each combination of types (ADR 0015).
- `type_name(value)` is the name of the type that the compiler knows. For an object kept as its base class, that is the
  base class.
- `value` is evaluated once and kept, so changing the variable in the body does not change the rounds, as with lists.
- `field` is no value of its own. It cannot be stored or passed on, and cannot change the field.
- Only the fields that the code there could name are included, so `private` and `protected` mean the same as
  everywhere. If a type has fields but none can be used, that is an error, since a loop that silently does nothing
  would look like a mistake elsewhere.
- Variables of the body belong to one round and can have another type in the next.
- `fields` and `type_name` are names that a program can give to functions of its own.

## Consequences

Nothing about types is in the program, and one that does not use this pays nothing. The cost is a copy of the body for
each field.

An `if` on the type of a field does not change what is checked. Code that treats types differently puts the value in an
`any` and uses `match`.

Left out: finding types or fields by a name that is only known when the program runs, listing methods, and making code
from text.
