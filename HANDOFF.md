# Handoff

State as of 2026-12-22. Update this file at the end of each work session.

## Done

The first milestone: `aion build` and `aion run` turn `examples/hello.aion` into a
native x86_64 Linux executable that prints `Hello, AION!`. The README lists what the
language supports and what it does not.

From 0.2: variables, assignment, function parameters, results, `return`,
`if`, loops, `for` over ranges, compound assignment, block scopes,
`float`, sized integers and conversions.

## Decisions

Recorded as ADRs, linked from `ARCHITECTURE.md`. In addition:

- An unescaped `{` in a string is an error, which keeps it free for interpolation.
- All planned keywords are already reserved.
- `import` parses but is rejected, since nothing can be imported yet.

## Environment

- Developed with Rust 1.85.0 and clang 23.1.7. QEMU is not installed; 0.6 needs it.
- Codex CLI 0.179.0 is installed and logged in. `codex exec -s read-only "<task>"`
  works for reviews.

## Known problems

- Endless recursion crashes with a segmentation fault instead of a clear error.
- Tested on x86_64 Linux, and in CI on macOS. Windows is untested.
- The minimum clang version (15) is reasoned, not tested.

## Next

Decide with the owner who owns a string computed at run time. Joining strings,
interpolation, collections and classes all depend on it, and it must fit the ownership
planned for 0.5. See `TASKS.md`.
