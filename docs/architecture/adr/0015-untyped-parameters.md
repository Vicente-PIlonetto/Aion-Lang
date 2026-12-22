# ADR 0015: One version of a function for each combination of types

Status: accepted, 2026-12-22

## Decision

- High-level functions can leave out the type of any parameter. Medium and low ones cannot.
- Each combination of argument types that such a function is called with makes a version of
  it. A version is checked and compiled like a function with those types written.
- An error in a version is shown once, in the body, with the types of the parameters.
- The body is also checked without those types, which finds errors such as unknown names even
  if nothing calls the function.
- A function can have up to 1000 versions.

## Why

- One type found from the calls would reject `add(1, 2)` next to `add("a", "b")`, and the
  answer could depend on the order of the calls.
- Values that carry their types while the program runs, as in Python, would make every
  operation slower and move errors to when the program runs.
- Versions cost neither. They cost compile time and size in the executable.

## Consequences

- An error that depends on the types only shows once a call uses those types. Files that offer
  public functions to others should write them.
- `average(10, 8, 7)` with whole numbers cuts off the fraction inside the function, following
  ADR 0003.
- Interfaces or traits can later say what a type has to offer, for errors at the call.
