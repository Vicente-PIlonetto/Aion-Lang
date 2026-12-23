# ADR 0036: Classes make objects that variables share

Status: accepted and implemented, 2026-12-22.

## Context

Structs are copied, which is simple and safe, but some things have an identity: a counter that several
parts of a program change, or a tree whose nodes grow. High-level files should do this as Python does.

## Decision

- `class Counter` is written like a struct, at all levels. `b = a` makes both the same object, and a
  change through one is seen through the other. Structs, lists and maps are still copied.
- `Counter(n: 1)` gives a value to every field, also those of the class it extends. There is no
  constructor to write yet.
- Methods can change the fields of `self`. So can anything that has the object, even through a `let`
  or a parameter, as only the variable itself stays the same.
- `==` tells if two variables have the same object.
- `class Dog(Animal, Named)` extends one class and has any number of interfaces, in any order. Fields
  and methods are inherited. A method of the same name replaces the one it inherits, and needs the same
  types. In high-level files it can leave them out.
- `super.name()` calls the method of the class that is extended.
- A `Dog` fits where an `Animal` is wanted. `match` finds out what an object is.

## Implementation

- An object is kept as a counted list with one struct, as an `any` or a value of an interface is
  (ADR 0033, ADR 0035). It knows its class, and becomes a value of an interface without a copy.
- Inherited fields come first, so code for a class works on objects of those that extend it.
- A method that is replaced somewhere has a function that compares the class of the object with those
  that replace it. Other methods are called directly.
- Calls can change an object that is being read, so what is read keeps its own references.

## Consequences

- An object is freed when nothing leads to it. Those that lead back to themselves are found by
  a collector (ADR 0045). Writing one ends the program with a panic about the stack.
- Programs without an operating system cannot use classes, as objects need memory from the runtime.
- Since ADR 0044, classes can both take types and extend others, and objects can be errors.
- Not yet: assigning to a field of what a call gives, as in `make().x = 1`. It is rejected.
