# ADR 0020: Below the high level, strings come from a library

Status: accepted, 2026-12-22

## Decision

- At the medium and low levels, a file needs `import std.string` to use strings. High-level
  files do not.
- The import is needed to name the type `string`, to keep a string in a variable, to join and
  compare strings, to use them in a `match`, to convert with `string(x)`, and for `{ }` in a
  text that is not printed at once.
- Without it, a text can still be printed, thrown and passed to a function, and the error of
  a `catch` can be used in the same ways.
- `print` and `println` write the parts of a text one by one. They build no string in
  memory, except the text of a list. Nothing is written until every part is known, so that
  an error in one of them leaves no half a line.
- `std.string` also has functions to search, cut, join and change text, at every level.
  Positions count characters, that is Unicode code points. None of the functions fails:
  `find` gives -1, and `slice` leaves out what is outside the text.
- `upper` and `lower` know the letters of every alphabet, from a table made with the Unicode
  data of Python. A letter stays as it is if its other case is several letters, as for the
  German `ß`, or takes another number of bytes. The language of the system does not matter.

## Why

- A string counts its references and takes memory at run time. The low level is meant for
  code where that must be a choice, and the import makes it visible at the top of the file.
- C programs can print a fixed text without a string type, and so can Isimud.

## Consequences

- Medium and low files that used strings must add the import. The error says so once for
  each file.
- The rule is about what a file writes. A library that it imports may use strings.
- The error of a `throw` is still a string of the runtime, also at the low level. A form of
  the language without a runtime will need other errors and texts made of bytes. That comes
  with pointers and manual memory.
- Finding a position takes time in proportion to the text before it.
