# ADR 0013: Three levels, two ways of writing, one language

Status: accepted, 2026-12-22

## Decision

- A file is written at one of three levels, chosen by its first line: `levelDefine: high`,
  `levelDefine: medium` or `levelDefine: low`. Without that line it is high. Only comments may come before.
  `level_define`, `LevelDefine` and the same words the other way around, as in
  `defineLevel`, are accepted too, and so are angle brackets around the level.
- **High** resembles Python: blocks by indentation, `and`, `or`, `not`, `elif`, `pass`, `#`
  comments, variables created by assigning to them, and statements outside functions, which
  form the `main` of the program.
- **Medium** is the way AION was written until now: braces, `let` and `var`.
- **Low** is medium with every variable type written. Pointers and manual memory will belong
  to it.
- The level changes how a file is read, not what programs mean. Types, operators and checks
  are the same, so `7 / 2` is `3` everywhere, and files of any level can import each other.
- The words one level uses are reserved at all levels, so that every name can be used from
  every file.

In high-level files:

- A variable keeps the type of its first value in the whole function.
- It can be used where every path has given it a value. After an `if` or `match` whose
  blocks all set it, it stays.
- Parameters can change. Loop variables and the names of a pattern cannot.
- A function without `->` has the type of its first `return`. Without a `return` that gives
  a value, it has no result.
- Functions do not see the variables outside them.

## Why

- A line instead of an import, because the compiler must know how to read a file before it
  reads anything in it.
- Three levels but two ways of writing, because each one needs its own documentation, tests
  and tools.
- Types stay fixed, unlike in Python, since the compiler produces native code without a
  runtime that tracks types. Parameters keep their written types until there are generics.

## Implementation

The lexer reads the level and turns indentation into tokens. The parser builds the same tree
for all levels, and records the level for the few rules that type checking has to apply. The
code generator does not know about levels.

The result types left out are found while bodies are checked. A function that uses such a
result too early is checked again once it is known. If every `return` of a function needs its
own result, that is an error that asks for the type.

## Consequences

- Files written before this decision need `levelDefine: medium` as their first line. The error for
  a brace in a high-level file says so.
- Messages and documentation have to name the right spelling for each level.
