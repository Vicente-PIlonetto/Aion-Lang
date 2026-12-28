# ADR 0059: Packages, and the C and Rust code of a project

Status: accepted

## Context

ADR 0010 and ADR 0046 left packages for later, and ADR 0014 asks for a build system that runs the tools of other
languages. Until now a program could only import its own files, and Rust code had to be built by hand.

## Decision

### Packages

- A project with a `lib` can be imported. `import shapes` leads to that file and `import shapes.circle` to another one
  next to it. `main` stays for programs, and a project can have both.
- `[dependencies]` names each package and where it is: `path` for a folder, `git` for a repository, with one of `tag`,
  `branch` and `rev`. The key is the name in imports, so a package can be renamed where it is used.
- Files see the modules of their own package and the dependencies in its `isimud.toml`, and nothing else. A module and a
  dependency with the same name are an error.
- `isimud.lock` has the commit of everything from Git. Only `isimud fetch --update` looks for newer ones.
- A program has one package of each name. Two sources or commits for the same name are an error, instead of a choice
  that nobody made.
- There is no registry. It would need a server, accounts and moderation, and can be added as another kind of source.
- Commands that build download what is missing. Editors never do, and show an error at the import.

### C and Rust

- `[c]` has the `sources`, folders to `include` and `libraries` of the system. There are no options for clang.
- `[rust]` has `crates`, which Cargo builds as static libraries.
- All of it goes to `build` in the project, never into a package. A C file is compiled again if the contents of any
  file that it read changed, or the options or clang did. Cargo decides for itself.

### Trust

- Building Rust can run any code, through build scripts and macros. A package from Git whose Rust would be built needs
  `allow-build = true` in the project itself. What the package says about its own dependencies does not count.
- Addresses have to start with `https://`, `ssh://`, `git@` or `file://`. Git gets the same limit, as `ext::` would run
  a program.
- What comes from Git cannot name folders outside of its repository in `path`, `lib`, `[c]` and `[rust]`.

## Implementation

The crate `isimud-packages` does all of this, with a small reader for the TOML it needs. The compiler gets a list of
packages, each with its folder and which others it sees, and a list of things to link.

## Consequences

- A project with only Isimud and C needs nothing but clang, and Git if it has packages from there.
- Packages cannot choose between versions of others, so libraries should ask for few of them.
- A header that appears in an earlier folder than the one used before is not noticed. `isimud clean` helps then.
- C++ and Rust for machines without an operating system are errors for now.
