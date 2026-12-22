# ADR 0006: `for` counts through ranges of integers

Status: accepted, 2026-12-22

## Decision

- `for name in start..end` leaves `end` out and `start..=end` includes it.
- The bounds are integers of one type and are evaluated once, `start` first, before the first round.
- The range is empty if `start` is past `end`.
- The loop variable belongs to the body and cannot change.
- A range may touch either limit of its type without overflowing.
- Ranges exist only in `for`; they are not values yet.
- `a += b` means `a = a + b`, and so on for `-=`, `*=`, `/=` and `%=`. It is a
  statement and only a `var` can be its target.

## Consequences

- Changing a variable used as a bound does not change how often the loop runs.
- Counting down, or in steps, needs `while` for now.
- Iterating over collections needs traits. Ranges can then become ordinary values
  without changing what these programs mean.
