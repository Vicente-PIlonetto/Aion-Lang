# ADR 0068: Names of arguments, and building structs

Status: accepted

## Decision

**Arguments can have the names of their parameters**, as the fields of structs do: `open(address, read_only: true)`.
They follow those without a name, in the order of the parameters. Arguments run as they are written, so the order of
effects can be read from the call, and the compiler needs no hidden variables. Built-in functions, calls through a
pointer and the values of enum variants take no names.

**`build[T](source)`** makes a struct. For each field, the compiler writes a call of the method of `source` named after
the type of the field: `int`, `float`, `decimal`, `bool` or `string`. Nothing is looked up while the program runs, and any
type with these methods can be a source. `std.db` needs it for rows.

Only code that can use all fields of a struct builds it, so a file still controls its private ones. A function that
takes a type gets that right along with the type, if the code that calls it has it. Otherwise each field for `std.db`
would have to be `public`.

## Alternatives

- **Any order for named arguments**, as in Python. What runs first would then depend on the declaration.
- **`field.value = ...` in a `for` over the fields.** A struct would exist before its fields have values.

## Consequences

- The name of a parameter is part of what a library offers. Changing it can break programs.
- Fields that are lists, structs or optional cannot be read yet.
- A function can have two versions for a type, one that may build it and one that may not.
