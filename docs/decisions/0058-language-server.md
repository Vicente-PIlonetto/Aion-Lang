# ADR 0058: A language server that asks the checker

Status: accepted

## Context

The VS Code extension ran `isimud check` after each change and `isimud complete` for each suggestion. Other editors would
have needed the same work again, and neither command could tell the type of a name or where it comes from.

## Decision

- `isimud lsp` speaks the Language Server Protocol through standard input and output. It is part of the compiler, so both
  always have the same version. The crate `isimud-server` has the protocol, and reads and writes its JSON itself.
- The checker notes what each name means where it finds that out (`check/uses.rs`), and only if asked to. There is no
  second, simpler resolution of names that could disagree with the compiler. The types are looked at once checking
  ends, as many are found late.
- Hover, definitions and references work on what can be understood of a file with errors.
- Each request checks the program again. Nothing is kept between them, so nothing can be out of date.
- One thread answers in order. Files are checked for errors once the editor has been quiet for a moment, one at a time,
  so that a request never waits for more than one of them. A request that was cancelled while it waited is not answered.
- A panic of the compiler ends the request and not the server.
- There is no renaming. References inside a function that takes any type and is never called are not all known, and a
  name that is changed in only some places breaks a program.
- The VS Code extension has a small client of its own instead of a package, and all its features but colors and running
  come from the server.

## Consequences

- An editor needs a few lines of settings.
- A new kind of name in the language has to be noted in the checker, or editors say nothing about it.
- Very large programs could need results that are kept between requests.
- The compiler keeps running while an editor is open. On Windows, updates move the old executable aside.
