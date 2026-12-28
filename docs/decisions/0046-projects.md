# ADR 0046: A project is a folder with an `isimud.toml`

Status: accepted and implemented, 2026-12-23.

## Context

Every command needed the path of the main file. Starting a program meant making the folder, the file and the
`.gitignore` by hand. ADR 0010 left room for an `isimud.toml`.

## Decision

- `isimud init` makes a project in a folder that exists, and `isimud new` in a new one, as Cargo does. They write
  `isimud.toml`, `src/main.imud` and `.gitignore`, and start a Git repository if there is none around it.
- Nothing that exists is overwritten. A `src/main.imud` or `main.imud` that is there becomes the program of the
  project, and `.gitignore` only gets the line it lacks.
- `isimud run`, `build` and `check` without a file use the project of the current folder or the nearest one above
  it. With a file, they work as before and do not look for a project.
- `isimud.toml` has `name` and `main` under `[package]`. Any other key is an error, as it would do nothing yet.
- In a project, arguments for the program come after `--`, since the first one would be taken for a file.

## Implementation

`crates/isimud-cli/src/project.rs` reads the few forms of TOML that the file needs, so the compiler still has no
dependencies. The compiler itself knows nothing of projects: it still gets a main file.

## Consequences

- Imports start from the folder of the main file, so from `src`.
- Versions, dependencies and foreign code of a project come with packages, in 0.9, and extend this file.
