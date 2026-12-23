# Working on AION

Instructions for coding agents, and the rules that `CONTRIBUTING.md` sums up for people.
Both this file and `CLAUDE.md`, which points here, stay at the root, where tools look for them.

## Start here

1. Read `docs/HANDOFF.md` for the current state and `docs/TASKS.md` for what is next.
2. Read `docs/ARCHITECTURE.md` before changing how stages interact.

## Commands

    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace          # needs clang
    cargo run -- run examples/hello.aion
    python3 site/build.py           # runs the examples of the docs; needs a debug build

All of them must pass before a change is done.

## Rules

- Write a failing test first, then the code.
- Never fake a feature. Reject what is not implemented with a clear error; do not
  add stubs that pretend to succeed. Never invent benchmarks or results.
- Do not claim a safety guarantee that tests do not back.
- Code, documentation and messages are in English.
- No `unsafe` in the compiler. Ask before adding a dependency.
- Create a crate only when it has content.
- Update the pages in `site/content` when the language changes. `site/build.py --bless`
  rewrites the expected outputs; read what it changed.
- Change the grammar file together with the lexer or parser.
- Record architectural decisions as ADRs in `docs/architecture/adr/`.
- Update `CHANGELOG.md`, `docs/TASKS.md` and `docs/HANDOFF.md` with the change.

## Git

- `main` is protected. Work on a branch and open a pull request.
- Commits are authored by the repository owner alone. Do not add `Co-Authored-By`
  trailers or "generated with" lines for any agent.
- Do not publish releases or change repository settings without permission.
- Never overwrite someone else's uncommitted changes.

## Sharing work between agents

- One agent leads a task. It delegates, reviews, integrates and tests.
- Two agents never edit the same files at once. Give each its own files, or its
  own branch in a separate `git worktree`.
- Check that the other agent's CLI is installed and logged in before relying on
  it, and report only what it actually returned.
- Verify findings from a review before acting on them.
