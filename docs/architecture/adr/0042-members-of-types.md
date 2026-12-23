# ADR 0042: Constructors, access, abstract classes and members of the type

Status: accepted and implemented, 2026-12-22. Adds to ADR 0036 (classes) and ADR 0037 (`drop`).

## Context

Classes had fields, methods, inheritance and `drop`. An object could only be made by naming all its fields, so
it could not check or compute them, and any code of the same file could change them.

## Decision

The words mean the same at all three levels. Only braces and types differ.

- **`fn init(self, ...)`** makes objects: `Account("ana")`. With one, the fields can no longer be given by
  name. A class inherits the `init` of the one it extends, unless it adds fields that would have no value.
  Structs have no `init`, as methods get a copy of them. A function without `self` can make them.
- **All fields get a value.** An `init` that can end without giving one is an error, and so is reading a
  field, or using `self` as a whole, before. The `init` of a class must call `super.init(...)` if there is
  one. If that one uses the whole object, for example to call a method, the own fields come first, since
  the class can replace that method.
- **An `init` that fails** frees the object. As in C++, `drop` only runs for the classes whose `init` had
  finished, so a `drop` never sees a field without a value.
- **Defaults** of fields are plain values: numbers, `true`, `false`, `null`, strings, and lists and maps of
  them. Each object gets its own list, unlike the defaults of Python.
- **Functions of a type** have no `self` and are called on it: `Account.open("ana")`. They are how to write
  factories, also with a `private` `init`. **Constants** (`const LIMIT = 10`) are plain values too.
- **Access.** `private` is for the type itself, `protected` for a class and those that extend it, no word for
  the file, `public` for all. Replacing a `private` method is an error, as is making one that is `public`
  less visible with a word.
- **`abstract class`** has no objects of its own. Its `abstract fn` have no body, and each class that extends
  it writes them or is abstract too.

## Alternatives

- `__init__` or a function with the name of the class: `init` reads the same at all levels, next to `drop`.
- `static fn`: the missing `self` already tells it, as in Rust.
- Running `super.init` first by itself, as C++ and Java do: then its arguments could not depend on anything
  computed before, and the call would be hidden.
- Zero as the value of forgotten fields: hides mistakes, and an object has no zero.

## Consequences

- `private` on a field or method of a type now means less than before, when it was the same as no word.
- There are no variables that belong to a class. One outside functions does the same (ADR 0040).
