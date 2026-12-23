# Handoff

State as of 2026-12-23. Update this file at the end of each work session.

## Done

The first milestone: `aion build` and `aion run` turn `examples/hello.aion` into a
native x86_64 Linux executable that prints `Hello, AION!`. The README lists what the
language supports and what it does not.

From 0.2: variables, assignment, function parameters, results, `return`,
`if`, loops, `for` over ranges, compound assignment, block scopes,
`float`, sized integers and conversions.

0.3 is done: modules, structs, enums, `match`, levels, lists, maps, errors with types and the
first libraries.

## Decisions

Recorded as ADRs, linked from `ARCHITECTURE.md`. In addition:

- Strings are counted references (ADR 0008). In the code generator the value of a string
  expression must be stored, returned, passed on or released exactly once. The tests
  named `..._freed_exactly_once` count them.
- Structs are copied (ADR 0011). The strings inside one follow the same rule as others.
- The documentation site is built by `site/build.py` and published by
  `.github/workflows/pages.yml` from `main`.
  `site/assets/vytra.css` is a copy of `packages/css/dist/vytra.css` of Vytra UI at `6ad68ad`.
  Do not edit it; `style.css` has what differs.
- The owner wants the documentation apart for each level. A lesson in `LESSONS` of
  `site/build.py` is one file that makes three pages: `<!-- medium low -->` starts text for those
  levels and `<!-- all -->` ends it. A new lesson needs examples for each level.
- `install.sh` and `install.ps1` build from source and set up `PATH`. Their tests in
  `scripts/` run in CI; the Windows one changes the PATH of the user while it runs.
- A file is high-level unless it declares another level (ADR 0013). `lex_at` gives tests
  another default. The levels differ in the lexer, the parser, and where
  `Checker::is_high` is used.
- `editors/vscode` holds the VS Code extension. It has no dependencies and calls
  `aion check --json --stdin --module` and `aion complete`. Its README tells how to test it.
- `aion complete` puts the name `MARKER` where the cursor is and checks the program. Where the
  checker meets it, `check/complete.rs` lists what fits, so a new kind of name, member or type
  must be added there. `aion-driver/src/complete.rs` finishes unfinished lines and picks the
  keywords.
- A function without parameter types has one version for each combination of types it is
  called with (ADR 0015). They are found together with the result types, in
  `check/results.rs` and `check/generics.rs`. Methods are functions with an
  `owner` (`check/methods.rs`), and an `any` is kept like an error.
- So is a value of an interface. Its methods are functions made in `check/interfaces.rs`, which compare
  that type with those in `boxed_types` and call the right method.
- An object is a list too, with the struct of its fields alone (`Type::Class`, ADR 0036). `Deref` leads
  from it to the fields, and never copies it. Those of the class it extends come first. A method that
  another class replaces has a second function, made in `check/classes.rs`, which picks one.
- What a class extends is in `bases`, by module and name, and each version finds its own `base`
  (ADR 0044). `method_by_name` looks in both. `Param` finds the types that the creation of an object leaves out.
- The collector in `aion_rt.c` calls the `release` of an element with `visit` set to learn what it leads to
  (ADR 0045). So `release` must only release, apart from `aion_rt_drop`, and every reference
  that the program holds must be counted when an object is created.
- Releasing a value can run code of the program: the `drop` of an object (`aion_rt_drop`). So release
  only once lists, maps and variables are in a valid state. `Expr::has_call` is true for objects made in
  an expression, for the same reason.
- Structs and enums that take types are a `Template`, which has a version, an ordinary struct,
  for each combination (ADR 0032). `check/templates.rs` makes them and finds the types that calls
  leave out. While a version is checked, `type_arguments` tells what `T` is.
- High-level files divide as Python does (ADR 0016). There `//` is an operator, and only a
  line that starts with it is reported as a wrong comment.
- Lists are copied when they change (ADR 0017). `check/lists.rs` checks them. In the code
  generator `Part` is a place inside variables, and `locate` finds its address.
- A map is a list of entries with a table after them (ADR 0024). The code generator releases
  and retains it as a list, but `own` and what adds or removes keys have functions of their own.
- Errors are returned next to the result (ADR 0018). Each is a list with one element, whose
  `AionElement` is its type (ADR 0026). In the code generator, a value that
  waits while another expression is evaluated goes through `hold`, or an error leaks it.
- Every way out of a `Finally` stores the number of its `Exit` and jumps to the only copy of
  the last block, which then goes on with it (ADR 0018). `defer` can use the same.
- The brand files are in `assets/branding` (`BRANDING.md`). `scripts/build-icons.py` makes the
  icons, also those of the site and the extension; the banners in `docs/images` hold a copy.
- `aion-cli/src/welcome.rs` draws what `aion` shows. It has no dependency and no `unsafe`, so it
  asks `stty` or `mode con` for the width, and runs `cmd` once to turn on colors on Windows.
  `scripts/test-welcome.py` and `.ps1` run it in real terminals.
- `std/io.aion` declares `std.io` and the runtime defines it (ADR 0019). A new module also
  goes in `LIBRARY` in `aion-driver/src/load.rs` and in `LIBRARIES` in `site/build.py`, with
  one page for each level, as the owner asked.
- `std/math.aion` has functions with and without a body. Only the library can declare constants of a module, as
  `public const` outside a type; `module_constant` finds them.
- The library of 0.8 (ADR 0048) has private functions without a body, which the runtime defines, and public ones
  that call them. Open files, programs and connections are tables in the runtime behind `files_mutex`. What waits
  must not hold it.
- `pop` changes a variable inside an expression (ADR 0021). In the code generator, evaluate
  everything that may hold one before taking the address of a part of a variable.
- Low-level files have no `int` or `float`, and convert with `as` and `parse` (ADR 0022).
  `Checker::show` names types as the current file does.
- Below the high level, strings need `import std.string` (ADR 0020). `Checker::uses_string`
  is called wherever a file needs it.
- All planned keywords are already reserved.
- `aion-cli/src/project.rs` makes projects and reads `aion.toml` (ADR 0046). The driver only gets a main file.
- Threads get copies (ADR 0047), so counts stay as they are. `check/threads.rs` checks what goes to a thread and
  which variables it uses. The runtime for them is behind `AION_RT_THREADS`, which `link.rs` sets when the program
  has a handle type. New state in the runtime needs `PER_THREAD` or a lock. Names there must not clash with
  those of the C library on Windows, such as `tell`.
- `aion-driver/src/load.rs` finds and parses the files of a program (ADR 0010).
  Diagnostics carry the index of their file.

## Environment

- Developed with Rust 1.85.0 and clang 23.1.7. QEMU is not installed;
  `scripts/test-kernel.sh` needs it, and takes other paths in `QEMU_X86_64` and `QEMU_AARCH64`.
- Codex CLI 0.179.0 is installed and logged in. `codex exec -s read-only "<task>"`
  works for reviews.

## Known problems

- A function with more than 128 KiB of variables can still crash on stack overflow
  (ADR 0009).
- Tested on x86_64 Linux, and in CI on macOS and Windows.
- The minimum clang version (15) is reasoned, not tested.

## Next

The owner wants everything up to 0.6 finished, with one pull request for each finished version.
0.4 to 0.7 are finished. 0.8 is on the branch `feat/library`: the libraries are done; reflection and code that
runs while compiling need a design that the owner approves. Harpia Linux will use AION later. Fuzzing is left from 0.1. See `ROADMAP.md` and `TASKS.md`.
