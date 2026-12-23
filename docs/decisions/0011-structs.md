# ADR 0011: Structs are values

Status: accepted, 2026-12-22

## Decision

- Assigning, passing or returning a struct copies it. After `var b = a`, changing `b.x`
  leaves `a` alone. Shared objects are left to classes, planned for 0.4.
- `Point(x: 1, y: 2)` creates a struct. Every field is given by name, once, in any order.
  The values are evaluated in the order written.
- Fields can change only if the variable is a `var`. A `let`, a parameter or a loop
  variable protects everything inside it.
- `public struct` lets other files use the type, and `public` before a field lets them use
  that field. A struct with a private field can only be created in its own file.
- A public function or field cannot have the type of a struct that is not public.
- A struct cannot contain itself, directly or through others, as it would have no end. Since
  ADR 0017 it can through a list.
- A struct holds at most 1000 values, counting itself, its fields and what is inside them.
- Structs cannot be compared or printed yet.

The alternative was to share structs by reference, as Python and Java do with objects.
Copies need no allocation, which low-level code depends on, and no change can come from
somewhere unexpected.

## Consequences

- Each string in a struct is counted on its own. Copying a struct retains all its strings
  and dropping it releases them. Reading one field retains only that field.
- In LLVM IR a struct is a first-class value of a named type. LLVM decides how to pass it,
  so the layout and calling convention do not match those of C. Interoperability with C
  will need a way to ask for them.
- Large structs are costly to copy, and executables are not optimized yet. The limit on
  size keeps that cost, and the code generated for it, bounded.
- Adding a private field to a public struct breaks the files that create it.
- Functions and structs share one set of names in a file, since both are used as `name(...)`.
