# ADR 0019: The standard library starts with `std.io`

Status: accepted, 2026-12-22

## Decision

- Modules whose name starts with `std` belong to the standard library. They are part of the
  compiler and imported like any other: `import std.io`. A program cannot use that name for
  its own.
- `print`, `println`, `len` and conversions such as `int(x)` stay built in. Everything that touches
  files or the keyboard needs the import.
- `std.io` has `input`, which writes a question first, `read_line`, `read_file`, `read_lines`, `write_file`, `append_file`,
  `delete_file` and `list_folder`, which sorts the names, as systems do not. All can fail, and report it as an error (ADR 0018).
- `println` writes a value and ends the line, and `print` leaves it open, as in Rust. At the
  high level this differs from Python, where `print` ends the line, so that each word means
  the same at every level. On a terminal, `print` shows its text at once.
- A library works at every level that it makes sense for, and the documentation has one page
  for each of those levels, with the examples in its syntax.
- Text is UTF-8. Input that is not is an error, so that every string stays valid.
- `int`, the other integer types and `float` also convert a `string`. Since the text may not
  hold a number, that is an error and not a panic: it depends on who types it.

## Implementation

- `library/std/io.imud` declares the functions, and `isimud-driver` embeds it. A function that ends
  with `;` in place of a body is defined by `library/runtime/isimud_rt.c`, as `isimud_rt_io_NAME`. Only
  files of the library can do that; calling C from programs waits for its own ADR (0014).
- A function of the runtime that fails leaves its error in a variable, which the program
  takes right after the call. The place in the message is that of the call, in the program.

## Why

- Declaring the functions in Isimud gives them types, errors and imports without special cases
  in the type checker.
- One function that returns an error replaces the two that were planned, one that stops the
  program and one that returns a result: without a `try`, the error stops it too.

## Consequences

- Files are read whole. Reading piece by piece, bytes and changing folders are left for later.
- The reasons in messages come from the C library, so they can differ between systems.
- On Windows, `read_line` reads a console as UTF-16, since the C library would not give
  letters outside ASCII as UTF-8. Files and redirected input need no such care.
