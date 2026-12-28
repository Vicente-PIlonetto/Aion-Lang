# ADR 0077: Writing a file at another level

Status: accepted

## Context

A program can have files of all levels, and the documentation advises to move only the parts that need it to a lower one.
Until now that meant writing the file again by hand: types, braces, `let` or `var`, and the places where the same text
gives something else, such as `/`, `%` and `items[-1]` (ADR 0013, ADR 0016).

## Decision

`isimud convert main.imud --to low` writes a file at another level. The program does the same as before.

- **It changes the text, and does not print the tree.** Each difference is an edit of the source, so comments, empty
  lines and the order of things stay. `isimud_format` then puts the spaces and the indentation right.
- **It goes one level at a time**, from `high` over `medium` to `low` or back. Each step only knows two levels.
- **Types come from the checker**, which notes what it found for each variable, parameter and expression. If a
  function without types is called with several, the command asks for a type of its own, as in `fn first[T](item: T)`.
- **What has no counterpart is an error with its line**, such as pointers above the low level, and the file stays as it
  was. The command names all of them at once.
- **The result is checked before the file is replaced.** If it has errors, the file stays as it was, and the
  command shows them.

This is a crate, `isimud-convert`, after `isimud-sema`. Editors use `isimud convert --stdin`, and VS Code has a command for it.

## Alternatives

- **Printing the program from its tree.** Simpler, but it loses the comments and the way the text was written.
- **Marking what could not be converted with a comment.** The file would not compile, and its owner might only see that
  later.
- **Converting a whole project.** Files of different levels work together, so there is no need to do all at once.

## Limits

- There and back is not the same text: types that were written stay written.
- A function that nothing calls, with parameters without types, cannot leave the high level until they have some.
- `medium` to `low` writes `i64` for `int`, as they are the same. Choosing smaller ones is up to who knows the program.

## How it is tested

Every program of `examples` is written at the other two levels, and must print the same. Other tests are for each
difference between the levels and for each thing that has no counterpart.
