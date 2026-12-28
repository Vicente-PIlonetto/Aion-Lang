# ADR 0057: A formatter that only changes the space between tokens

Status: accepted

## Context

Code that looks the same everywhere is easier to read, and nobody has to discuss it. Formatters that write a program
again from its syntax tree have to put back every comment, and need a rule for each construct before they can be used.

## Decision

- `isimud fmt` works on tokens. It changes the spaces and empty lines between them and nothing else: it neither breaks
  nor joins lines, and does not touch strings and comments.
- There are no options. A block has four spaces more than the line that opens it, and so has what is in brackets. There
  is at most one empty line. Operators with two sides have spaces around them, and those with one side none after them.
- What has more than one common form stays as the author wrote it: ranges, slices, and the space before a comment at
  the end of a line, which may be aligned with others.
- Before it writes, it reads the result again. If the tokens, comments or lines are not the same, the file stays as it
  is and the command fails.
- A file with errors of syntax stays as it is.
- The files of this repository are formatted, which a test checks. The fuzzer formats whatever parses, and expects that
  doing it twice changes nothing more.

## Consequences

- It works for all levels with the same rules, and new syntax rarely needs new ones.
- Long lines stay long.
- Arguments that were aligned with the bracket before them move to four spaces.
