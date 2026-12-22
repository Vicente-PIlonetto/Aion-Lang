# ADR 0025: Parameters can have a default

Status: accepted, 2026-12-22

## Decision

- `fn greet(name: string, greeting: string = "Hello")` lets a call leave `greeting` out, at all
  levels. In a high-level file, a parameter without a type can have a default too, and takes
  its type when a call leaves it out.
- A default is a number, `true`, `false` or a string. The parameters with one come last.
- Arguments are still given by position.

## Why

- `io.input()` and `io.input("Name: ")` are both natural to who comes from Python. Without
  defaults, that would need two functions or a special case in the type checker.
- A plain value has the same meaning in every file, so it does not matter whether it is evaluated
  in the call or in the function, or how often. Other expressions can be allowed later.

## Implementation

- The type checker adds the missing arguments to the call. The code generator knows nothing
  about defaults.
