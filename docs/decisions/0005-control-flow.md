# ADR 0005: Structured control flow, without a MIR for now

Status: accepted, 2026-12-22. The MIR arrived with ADR 0074

## Context

The planned pipeline has a mid-level representation (MIR) made of basic blocks,
between the checked program and LLVM IR. Control flow was the first candidate to
need it.

## Decision

- `if`, `while` and `loop` stay nested statements in the HIR. Code generation turns
  them into LLVM blocks directly.
- The MIR waits for ownership. Moves, borrows and destructors have to be tracked
  along every path, which is what basic blocks are for. Until then a MIR would only
  copy the HIR.
- Conditions are `bool`, need no parentheses, and bodies always have braces.
- `if` is a statement, not yet an expression.
- A block has its own scope. It cannot redeclare a name that is visible, but separate
  blocks can use the same name.
- `break` and `continue` act on the innermost loop.
- A function with a result must return on every path. A `while` is assumed to end;
  a `loop` ends only through a `break` that can be reached. Since 0.6 this also holds
  for `while true`, written exactly so, as Python programs have no `loop`.
- Unreachable statements are checked but not compiled.

## Consequences

- Whether a function can end without a result is decided from the shape of the code,
  never from the values of conditions, except for a plain `while true`.
- A condition is followed by `{`, so a future struct literal such as `Point { x: 1 }`
  will need parentheses there, or another syntax.
- `if` can become an expression later without breaking programs.
