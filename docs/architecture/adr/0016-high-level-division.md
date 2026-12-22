# ADR 0016: High-level files divide as Python does

Status: accepted, 2026-12-22. Changes ADR 0003 and ADR 0013 for high-level files.

## Decision

In high-level files:

- `/` takes any two numbers, even of different types, and gives a `float`.
- `//` divides two numbers of the same type and rounds down. `%` is its remainder, with the
  sign of the right side. For `float` they give the same results as Python.
- Dividing by an integer that is zero panics. Dividing by a `float` follows IEEE 754.

Medium and low files keep the division of Rust and C, and there `//` starts a comment.

## Why

- `average(10, 8, 7)` gave `8` without any sign that something was lost. Whoever writes at the
  high level expects `8.33`.
- `//` that cut off instead of rounding down would look like Python and differ from it for
  negative numbers. `%` has to follow `//`, or `a // b * b + a % b` would not be `a`.

## Consequences

- Moving code between levels can change what `/` and `%` give. The page on levels says how.
- A result of `/` cannot go into an `int` variable. The error suggests `//`.
- `//` at the start of a line in a high-level file is still reported as a wrong comment.
- Integers beyond 2^53 are rounded to a `float` before `/` divides them, which can differ from
  Python in the last digit.
