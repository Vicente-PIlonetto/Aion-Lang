# ADR 0081: JavaScript and TypeScript, in a process of their own

Status: accepted

## Context

The [roadmap](../roadmap.md) asks for JavaScript and TypeScript after Python. ADR 0014 planned to put a runtime inside
the process of the program. Node can be embedded only from a library that its installations do not bring, and engines
that are easy to embed have neither the modules of Node nor most packages of npm.

## Decision

- **The same model as Python** ([ADR 0080](0080-python.md)): `import javascript.lodash`, a process that starts with the
  first use, values that stay there as `javascript.Object`, and types that make values of Isimud from them. The compiler
  and the runtime have one part for both languages, and what differs is in one place for each.
- **The Node is the one of the user**: `ISIMUD_NODE`, then `node` or `nodejs`. It has to be 20 or newer.
- **A name is a file of the program, then a module, then a global.** `import javascript.prices` finds `prices.js` or
  `prices.ts`, `import javascript.fs.promises` the module `fs/promises`, and `import javascript.Math` what JavaScript has
  without an import. `date_fns` also finds `date-fns`.
- **TypeScript is run by Node itself**, 22.18 or newer, which leaves the types out. Older ones get an error that says so.
- **What the languages write differently follows Isimud**: classes are called without `new`, arguments with names become an
  object with options, and an index below zero counts from the end. Conditions follow JavaScript, where `[]` is true.
- **`await` waits for a promise.** JavaScript goes on only while the program waits for an answer, so that nothing of it
  runs at the same time as the program. What is left runs when the program ends.
- **Whole numbers above 2^53 become `bigint`**, and one that does not fit in the type asked for is an error.

## Alternatives

- **An engine inside the program**, such as QuickJS. Programs would need nothing installed, but most packages need Node.
- **Compiling TypeScript** to Isimud. The two languages do not mean the same, and packages come as JavaScript.
- **Reading the types of TypeScript** to find mistakes while compiling. It needs the compiler of TypeScript. It can come
  later without changing programs.

## Consequences

- A call costs about 9 µs where it was written. A million `float` go there in 0.02 seconds and come back in 0.06.
- A server in JavaScript answers only during an `await`.
- Mistakes in names and types are found when the program runs.
- `decimal`, functions, structs and classes of Isimud cannot be given to JavaScript.
- As with Python, the process is not a sandbox.
