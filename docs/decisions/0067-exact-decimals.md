# ADR 0067: Exact decimals

Status: accepted

## Decision

`decimal` is a type of the language at all levels. It holds a signed whole number of at most 38 digits and how many of
them come after the point, from 0 to 38, in 24 bytes. The runtime does the arithmetic.

- **38 digits** fit in 128 bits, and are the most that `DECIMAL` has in Firebird since version 4.
- **The zeros at the end stay.** `19.90` is written as `19.90`, and equal to `19.9`.
- **What has no room after the point is rounded**, with halves to the even neighbor. Otherwise `price / 3 * 2` would
  stop the program. What has no room before the point stops it, as for integers.
- **Text never loses a digit.** Reading one with too many is an error.
- **A `float` never becomes a `decimal` by itself**, at any level. `decimal(x)` takes the digits that `x` is written
  with, so `decimal(0.1)` is `0.1`. Integers are exact, so high-level files convert them alone.
- **Literals adapt** and keep all their digits, since the lexer notes them next to the nearest `float`.

## Alternatives

- **A struct of the library.** Operators and literals would need rules that other structs do not have.
- **`decimal128` of IEEE 754.** It holds 34 digits, and processors and C libraries that calculate with it are rare.
- **A fixed number of places.** Prices, rates and quantities have different ones.

## Consequences

- It is slower than `float`. Sums with the same number of places and products of small numbers take a short way.
- It is not a key of maps yet, `**` rejects it, and constants hold but do not calculate it.
- It has no form in C, so it goes there as text or through a pointer. Kernels do not have it.
