# ADR 0053: Constants, and code that runs while compiling

Status: accepted

## Context

Tables, sizes and limits are often the result of a small calculation. Programs then either repeat the calculation each
time they start, or hold numbers that somebody copied from elsewhere. At the low level the length of an array had to be a
number written in the program.

## Decision

- `const NAME = value` outside functions names a value that never changes, at all levels and in types as before. Its
  value is found while compiling, and the program has only the result. `public const` is for other files too.
- `const fn` marks a function that can also run while compiling. It is a promise to its callers: the compiler checks
  the whole function, and not only the calls that some constant makes. One that takes types is checked for the types it
  is used with, as `sorted` can do its work on numbers but not yet on tuples.
- The compiler runs the HIR itself. Overflow, a wrong index, a division by zero and an error that nobody catches are
  errors of the program, with the messages that they have when it runs.
- Nothing that depends on the computer or the moment can run: no files, network, clock, output or variables. The
  same program always compiles to the same result.
- Each constant can take 20 million steps, and calls can be 256 deep. A program cannot keep the compiler busy forever.
- What needs the runtime or C is rejected with its reason: classes, pointers, `try`, and changes between text and
  fractions. A result that differs from the one at run time would be worse than none.
- Lists and arrays whose values are all known are in the program from the start, also without `const`. Lists are copied
  before the first change, as with any list that has several owners.
- The length of an array can be the name of a constant. In the fields of a struct or a signature the constant cannot
  call functions, since their types are not known yet.

`comptime` stays reserved. A second language for the time of compiling was not wanted: a `const fn` is a function like
any other.

## Consequences

Two parts of the compiler know what an operation does: code generation and `check/run.rs`. A test runs the same
functions in both ways and compares the results; a new operation belongs in it.

A function that only ran while compiling is left out of the program.
