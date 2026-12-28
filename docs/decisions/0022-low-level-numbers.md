# ADR 0022: Numbers at the low level

Status: accepted, 2026-12-22

## Decision

- Low-level files have only the types whose name tells their size: `i8` to `i64`, `u8` to
  `u64` and `f64`. `int`, `uint` and `float` are errors that name the replacement. Error
  messages about a low-level file use its names too.
- A whole number that nothing else decides is an `i32` there, as in Rust and C. At the other
  levels it stays an `int`, which has 64 bits.
- Low-level files convert as in Rust: `x as u8` for numbers, and `text.parse::<u8>()` for a
  string. The other levels keep calling the type, as in `u8(x)`, for both. Neither level
  takes the form of the other.
- `as` binds tighter than the binary operators and looser than `-` and `!`.

## Differences from Rust

- `as` stops the program if the value does not fit, where Rust would cut bits off or take the
  nearest value. A silent change of the value is what the checks of Isimud exist to prevent.
- `parse` fails with an error that `try` handles or `throws` passes on. There is no `Result`.
  It ignores spaces and line breaks around the number, as the other levels do.

## Why

At the low level the size of a value matters, for memory, for registers and for other
languages, so a name that hides it does not belong there. The types themselves are shared:
`i64` is the `int` of a high-level file, so files of different levels work together.

## Consequences

- Low-level files that used `int`, `uint`, `float` or `u8(x)` must change.
- `len`, `find` and `string.length` give an `i64`, which does not mix with an `i32` by
  itself.
