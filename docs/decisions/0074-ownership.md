# ADR 0074: Memory with an owner, and the MIR that checks it

Status: accepted

## Context

Programs at the high and medium levels free memory by counting references. At the low level the program does it, and
nothing detects its mistakes (ADR 0023). These four compile today: using memory after `free`, freeing it twice, never
freeing it, and returning a pointer to a variable that is gone. The last one prints 7 in a usual build and 0 with
`--release`.

ADR 0005 left the MIR, the representation between HIR and LLVM IR, for when ownership needs it.

## Goals

- Low-level code without `unsafe` cannot use memory that is gone, free it twice or forget it.
- Programs of the high and medium levels stay as they are. So do pointers, for C and kernels.
- No lifetimes to write. Some correct programs are refused, and can use pointers as today.

Not a goal: replacing the counting of references, or the full expressiveness of Rust.

## Decision

### Owners

```rust
let nums: own []i32 = memory.own::<i32>(100);
nums[0] = 42;          // no `unsafe`, and the index is checked
consume(nums);         // now `consume` owns it
println(nums[0]);      // error: `nums` was given away in line 3
```

- `own []T` owns values side by side and knows how many. `own *T` owns one value, or is `null`.
- `memory.own::<T>(count)` makes the first, all zero. `memory.new(value)` makes the second.
- Storing an owner elsewhere, returning it, or passing it to a parameter with an `own` type moves it. The old variable
  cannot be used until it gets another value. If only some paths move it, it cannot be used after they meet.
- Memory is freed when the block of its variable ends, when the variable gets another value, and when an error leaves
  the function. A panic frees nothing, as today.
- A struct with an owner in a field is moved too, never copied, and frees what it has.
- `memory.take(node.next)` moves an owner out of a field and leaves `null`, or no values, there.
- `memory.free` and `memory.resize` take owners without `unsafe`.
- An owner leads to what pointers can (numbers, `bool`, pointers, arrays and structs of them) and to other owners.

### Loans

- `ref *T` and `ref []T` lend a value to read it. `ref var *T` and `ref var []T` also let it be changed.
- Where one is expected, an owner is lent by its name and a variable by `&x`.
- A loan can only be a parameter or a variable of a function. It cannot be in a field, a list or a variable outside
  functions, be returned, used by a function without a name, or go to another thread.
- While a loan is still used later, what it lends cannot be moved, freed, get another value or reach the end of its
  block. While a `ref var` is, nothing else can use what it lends.

```rust
struct Node {
    value: i32
    next: own *Node
}

fn own *Node add(first: own *Node, value: i32) {
    return memory.new(Node(value: value, next: first));
}

fn show(first: ref *Node) {
    var node: ref *Node = first;
    while node != null {
        print("{node.value} -> ");
        node = node.next;
    }
    println("null");
}
```

Nothing in it needs `unsafe`, and there is no `free_all`.

### Between owners and pointers

- In `unsafe`, `memory.release(owner)` gives the pointer, and whoever has it must free it.
  `memory.adopt(pointer, count)` makes an owner of what `alloc` gave.
- `unsafe` does not turn off the checks of owners and loans.

### Mistakes with pointers, and warnings

Until now the compiler only had errors. It gets warnings too:

- **An error** is for what has no meaning, is certainly wrong or breaks a promise of the language. Nothing is built.
- **A warning** is for what may be wrong, or is wasteful but safe. The program is built and runs.

| Mistake | |
| --- | --- |
| Using or freeing a pointer after every path to that place has freed it | Error |
| Returning the address of a variable of the function, or a view of one | Error |
| Breaking a rule of owners and loans | Error |
| Using or freeing a pointer that only some paths have freed | Warning |
| Memory from `alloc` in a variable that no path frees, returns, stores or passes on | Warning |

What goes through other functions, fields or the address of the pointer is not followed, nor variables that lead to the
same memory on some paths only.

- Warnings look like errors, with their place and a help, in the three languages. Editors show them in their own colour.
- `--strict` makes `isimud check`, `build`, `run` and `test` fail if there are any, for a CI.
- Those of packages that a project uses are not shown, as who builds it cannot fix them.
- Others, such as for variables that nothing uses, can come later.

### Words

`own` and `ref` are only words of the language before `*`, `[` or `var` in a type, so they can still be names. In
Portuguese they are `dono` and `ref`; in Spanish, `propio` and `ref`.

### The MIR

- A new crate, `isimud-mir`, between `isimud-sema` and `isimud-codegen`. A function is a list of blocks. Each has simple
  statements (assign, move, lend, release, use) and ends by going to other blocks, returning or failing. Each statement
  keeps its place in the file.
- It is made from the HIR. `defer`, `try` and leaving a loop become plain edges, so that a check follows every path
  without knowing about them.
- Checks: which variables were moved or freed (forwards), and which loans are used later (backwards).
- `isimud check`, `isimud build` and the language server all run it. In the first step only functions with pointers have a
  MIR, so other programs take no longer to compile.
- LLVM IR still comes from the HIR. A bug in the MIR can refuse a correct program or miss a mistake, but cannot make
  wrong code.

## Alternatives

- **Only errors.** Memory that is never freed is safe, and programs that work today would stop compiling.
- **Every error as a warning.** Programs with broken memory would be built, and owners would promise nothing.
- **Only finding mistakes with pointers.** Smaller, but promises nothing once a pointer goes to another function.
- **Lifetimes, as in Rust.** They accept more programs, but are the hardest part of Rust to learn, and rules for all
  low-level code would break programs that exist.
- **Loans without a type**, finding out whether a function keeps a `[]T`. There would be no word to learn, but changing
  the body of a function in a library could break those who call it.
- **Checking the HIR.** It is a tree, and each check would have to know how every statement leaves its block.

## Not included, for now

Owners in variables outside functions, in other threads, in functions without a name, as types of generic functions, and
in declarations of C; returning loans; lending two parts of the same memory with `ref var` at once.

## Order

One PR each, with its tests, and the pages of the site in the three languages.

1. Warnings, the MIR and the checks of pointers. Examples, library and benchmarks must still compile,
   except for real mistakes.
2. `own` and `ref`, with `examples/low/stack.imud` and `linked_list.imud` rewritten, and the editors' support.
3. Counting references less, using the MIR. Only what benchmarks show to be faster stays. None of it was, see
   [ADR 0078](0078-one-search-in-maps.md).

## How it is tested

- For each rule, programs that must be refused, with the message and its place, and similar ones that must compile.
- Accepted programs run with the sanitizers and with the runtime that counts what was never freed.
- `scripts/test/pointer-paths.py` writes random functions with pointers and runs each in a model of its own, along
  hundreds of paths. No error may be for a line that some path runs correctly.
- A generator writes random programs with owners and loans. Those that the compiler accepts must run without any report
  from the sanitizers.
- The fuzzer of the compiler goes through the MIR.
- The time of `isimud check` on the generated program of ADR 0065 grows by at most 5%.
