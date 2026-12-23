# ADR 0007: Numeric types and conversions

Status: accepted, 2026-12-22

## Decision

- Integers are `i8`, `i16`, `i32`, `i64` and their unsigned forms `u8` to `u64`.
  `int` is another name for `i64` and `uint` for `u64`: the same types, not merely
  compatible ones. Messages use the short names.
- `float` is 64-bit IEEE 754; `f64` is another name for it. It never panics:
  overflow gives infinity and `0.0 / 0.0` gives NaN.
- Types never convert by themselves. Both operands of an operator have the same type.
- A conversion is written like a call: `u8(x)`, `int(f)`, `float(n)`.
  - Between integers, and from `float` to an integer, it panics if the value does not
    fit. Fractions are cut off toward zero. NaN never fits.
  - From an integer to `float` it rounds to the nearest value.
  - A literal inside `u8(...)` takes that type, but an integer inside `float(...)` stays
    an integer: `float(7 / 2)` is `3.0`.
- A number literal takes the type its surroundings call for: the declared type, the
  parameter, the result, or the other operand. Otherwise it is `int` or `float`.
  - An integer literal can become a `float` if the value is exact. A literal with a
    fraction or exponent is always a `float`.
  - A literal that does not fit its type is a compile error.
- Integer overflow panics in every size, as in ADR 0003.
- Names of built-in types cannot be reused for functions or variables.
- `print` writes the shortest decimal that reads back as the same `float`, always with
  a `.` or an exponent.

## Later additions

- `i128`, `u128` and `f32` follow the same rules (2026-12-22). A literal becomes the nearest
  `f32`, and is an error if it is too large for one. In high-level files `/` gives a `float`,
  except that two `f32` give an `f32`.
- The runtime multiplies and divides 128-bit integers and converts them to and from `float`.
  LLVM would call functions for that which Windows does not have. It takes such numbers in two
  halves of 64 bits, since systems differ in how C passes them.

## Consequences

- Code that mixes sizes is longer, but no value changes silently.
- Arithmetic made only of literals follows the wanted type too, so
  `let x: float = 7 / 2` is `3.5`, while `let x = 7 / 2` is `3`.
- `int` is 64 bits on every target. Sizes that depend on the target (`isize`,
  `usize`) should wait for pointers.
- Conversions that wrap or saturate can be added as named functions.
- Calling a type to build a value is also how classes will be constructed.
