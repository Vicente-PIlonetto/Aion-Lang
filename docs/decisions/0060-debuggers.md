# ADR 0060: Information for debuggers

Status: accepted

## Context

A panic says where a program ended, but not how it got there. Debuggers for C work with any language that describes its
programs in DWARF, or in CodeView on Windows, and LLVM writes both from the same metadata.

## Decision

- `isimud build` writes the information unless it gets `--release`. There is no option: it costs a few kilobytes and
  milliseconds, and nothing while the program runs. `isimud run` and `isimud test` leave it out, as they delete the program.
- `isimud debug` builds a program and becomes gdb, with a script that shows strings, lists and maps.
- A statement of the HIR, `At`, says where the next ones are from. It does nothing, so passes ignore it.
- Each variable has one place in memory for the whole function (`alloca`), which is all that a debugger needs. It is
  declared after its first value, in a block of its own, so that nothing shows before that. At the high level,
  variables from inside an `if` or a loop belong to the function, as they do in the language.
- Functions of the standard library have no lines, as they have no files. Debuggers go past them.
- The language in the metadata is C99. DWARF has no number for Isimud, and debuggers know how to write values of C.

## Alternatives

- **Lengths in DWARF**, as Fortran compilers do, would show lists without a script. gdb 18 ends with a failed assertion
  for a list of lists, so types only describe the memory.
- **A debugger of its own**, or an adapter for editors, would repeat what gdb and lldb do.

## Limits

- Blocks inside each other are limited to 200 for each function, and columns to 65535, as LLVM takes no more.
- Only gdb on Linux is tested. The script is for gdb alone, which cannot read the `.pdb` files of Windows, so
  `isimud debug` is an error on other systems.
- Values of `any`, interfaces, errors and handles show an address.
