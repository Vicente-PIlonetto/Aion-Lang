# ADR 0047: Threads get copies, and share only through `Shared` and `Channel`

Status: accepted and implemented, 2026-12-23.

## Context

Reference counts are not atomic (ADR 0008), and lists change in place when nothing else uses them (ADR 0017).
Two threads that hold the same value would corrupt it. Atomic counts everywhere would slow down every program,
also those without threads, and would still not protect what an object holds.

## Decision

- `async f(x)` runs a call of any function or method of Isimud in a new thread of the operating system and gives a
  `Task[T]`. `await task` waits for its result. Functions are not marked, so there is one kind of function.
- A value that goes to a thread, or comes back, is copied with everything it leads to. Objects are copied too,
  and keep their shape, also when they lead back to themselves. So no counted reference is in two threads.
- Three types are shared instead of copied: `Task[T]`, `Shared[T]` and `Channel[T]`. Their counts are atomic.
- `lock n in shared` takes the value out for one block, and puts it back however the block ends. `get` and `set`
  copy the whole value. Locking twice in one thread is a panic instead of waiting forever.
- A channel keeps the order. Its room can be limited. `for` ends when it is closed and empty.
- An error in a thread is raised by `await`, so below the high level every `await` needs `try` or `throws`.
  The error of a task that nothing awaited ends the program once its last handle is gone.
- The compiler rejects an `async` whose function, or one that it calls, uses a variable outside functions that
  can change or that holds counted references. Constants, and handles that get one value at the start, are fine.
- Views, and objects of classes with a `drop`, cannot go to another thread. In an `any` or behind a base class
  this is found only while the program runs, and is a panic.
- When all threads wait for each other, the program ends with a panic.

## Implementation

`check/threads.rs` checks all of this. `Type::Sync` is a handle, and `Expr::Async`, `Expr::Sync` and `Expr::Next` use
it. The code generator makes one function for each `async`, which calls the target with the arguments that the
runtime copied. `IsimudElement` has a function that replaces the references in a value by copies for another thread.

The runtime has its own variables for each thread: the limit of the stack, the last error and the collector. All
this, and the locks around files and output, is only compiled into programs that have a handle type, with
`-DISIMUD_RT_THREADS`. Other programs are linked as before.

## Consequences

- Large lists cost a copy at each `async`, `send` and `get`.
- Each task is a real thread with a stack of 8 MB of address space. Waiting for many connections at once needs
  something else, which comes with networks in 0.8.
- Pointers at the low level are copied as addresses. Using the same memory in two threads is up to the program,
  and so are functions of C.
- Objects that lead back to themselves through a `Shared` or `Channel` are not freed, since each collector sees
  only its own thread.
- The compiler does not follow where a pointer to a function leads. If a thread calls one, every function whose
  address the program takes counts, so a program that is safe can be rejected.
- Bare targets have no threads.
