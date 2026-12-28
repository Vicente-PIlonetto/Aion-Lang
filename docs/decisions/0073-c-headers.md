# ADR 0073: Declarations from C headers

Status: accepted

## Decision

`isimud bind <header>` writes a low-level file with the functions, structs, enums and constants of a C header. It is a
file like any other: people read it, change what it is made from, and keep it with their program.

- **Clang reads the header**, with `-ast-dump=json` for the declarations and `-E -dD` for the macros. Isimud needs clang
  anyway, and it knows each extension of C that the headers of a system use.
- **What is not sure to be right is left out**, with its reason in a comment at the end. A struct whose place in memory
  Isimud cannot repeat, as with unions, packed structs and fields of some bits, only has pointers.
- **`char *` is `*u8`**, as `void *` is. Other pointers keep their type.
- **Macros are worked out by Isimud** if they are numbers or texts, with the types that C gives them.
- **The header decides what comes.** One of a project brings what it includes, except the headers of the system. One of
  the system comes alone, with the parts that the system divides it into.

## Alternatives

- **`import "sqlite3.h"` in programs.** Each build would need the header, the editor would have to run clang while
  someone types, and nobody would see what the names became.
- **libclang.** It is one more library to install and to ship, with a version of its own.
- **A parser of C in Isimud.** The headers of Windows and macOS alone need most of what clang knows.

## Consequences

- The file is for the system it was made on, as `long` and many structs differ on others.
- Clang can change its JSON. The tests run with the oldest and the newest version that Isimud takes.
- Functions that take or give a struct without a pointer wait until Isimud can pass one as C does.
