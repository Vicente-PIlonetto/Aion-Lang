# ADR 0002: A line break ends a statement

Status: accepted, 2026-12-22

## Context

Semicolons are optional, so the parser must decide whether a new line continues
the previous expression. `-` and `(` make this ambiguous:

    a
    -b

## Decision

Outside parentheses, a line break ends a statement whenever the statement is
complete at that point. A binary operator or the `(` of a call therefore belongs
on the same line as what precedes it. An expression continues after a line break
when it is incomplete (the line ends with an operator) or inside parentheses.

The lexer records on each token whether a line break came before it. The parser
does the rest.

## Consequences

- The meaning of a line never depends on the line after it.
- `1` followed by a line `+ 2` is an error, with a hint to move the operator. A
  following line `- 2` is a valid separate statement.
- Method chains with a leading `.` will need their own rule. Allowing it is safe,
  since no statement can start with `.`.
