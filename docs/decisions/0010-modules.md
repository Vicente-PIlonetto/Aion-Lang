# ADR 0010: One file is one module, found by its path

Status: accepted, 2026-12-22

## Decision

- Each file is a module. `import app.math` reads `app/math.imud`, starting from the
  root directory of the program.
- The namespace of the main file gives the root: `src/app/main.imud` with
  `namespace app.main` makes it `src`. Without a namespace, the root is the directory of
  the main file.
- A namespace may be left out. If written, it must agree with the path the file is
  imported by. In a main file without imports it is not checked, as nothing depends on it.
- There are three forms of import:
  - `import app.math`, used as `math.square(2)`;
  - `import app.math as m`, used as `m.square(2)`;
  - `import app.math.{square, half}`, used as `square(2)`.
- Only functions, structs and enums declared with `public` can be used from other files. Imports are not
  passed on: importing a module gives no access to what it imports.
- Modules can import each other. Nothing runs when a module is imported.
- `main` is special only in the main file.
- Two modules, or two functions, cannot go by the same name in a file. A module and a
  function can, since `f.g()` and `f()` cannot be confused. A variable hides a module
  with its name, as it hides a function. Enums are an exception; see ADR 0012.

## Consequences

- Finding a module needs no search and no configuration.
- File names used in imports must be valid names, so `my-lib.imud` cannot be imported.
- Names must agree in upper and lower case even where the file system ignores it.
  Otherwise a program could work on Windows and fail on Linux.
- Files are compiled together into one LLVM module. Compiling them separately can come
  later without changing the language.
- The planned `isimud.toml` may later name the root and other packages.
- A namespace spread over several files, which the plan mentions, is not supported.
