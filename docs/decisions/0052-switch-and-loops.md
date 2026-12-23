# ADR 0052: `switch`, `do`, labels and conditions in cases

Status: accepted

## Context

People who come from C, Java or Python look for `switch`, `do`, and ways to leave two loops at once. `match` was made
for enums: it demands every variant, which is a burden when a program only cares about a few numbers.

## Decision

- `switch` is a statement at all levels. It needs no `default`. A case never goes on with the next one, as that is
  almost always a mistake in C. A `break` inside of a case leaves the `switch`, as people expect from C, and
  `continue` acts on the loop around it.
- `match` stays the form that demands every variant. A `break` in it acts on the loop around it, as before.
- Both take ranges (`1..=9`) and conditions (`n if n > 9`). A case with a condition, or a range, does not count as
  covering anything: the compiler does not reason about numbers.
- `match` gives a value where one is expected. Without `else` it has to cover every variant.
- `do` runs its block once before it looks at the condition. `continue` in it goes to the condition.
- `name:` before a loop or `switch` names it, for `break name` and `continue name`.
- `else` after a loop exists only at the high level, where people know it from Python.
- `switch`, `case`, `default` and `do` are only words of the language where such a statement can be. They stay
  valid as names, so programs that use them keep working.

`until` and `repeat 3` were left out: `while` and `for` say the same.

## Consequences

The HIR has no new statements. `break` and `continue` say how many loops they leave, and `switch`, `do` and `else`
become a `loop` that runs once or an `if`. Code generation, and what it knows about dropping values, `defer` and `finally`,
stays the same for all of them.

A variable that gets its value in every case still may lack one when a `break` can leave the `switch` early, and the
compiler says so.
