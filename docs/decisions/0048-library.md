# ADR 0048: The library for time, random numbers, folders, programs and networks

Status: accepted, 2026-12-23

## Decision

- `std.time`, `std.random`, `std.path`, `std.process` and `std.net` are new. `std.io` works with folders and
  `std.env` reads variables of the system.
- What needs no system is written in AION, such as the calendar, and the runtime has the rest.
- **Time.** A moment is a `float` with seconds since 1970 in UTC. `monotonic` is a clock apart, since the
  other can go back. A `DateTime` is a struct with an offset. Names of months and other zones are left out.
- **Random numbers** come from xoshiro256**, which starts from bits of the system. Each thread has a state of
  its own (ADR 0047). With `seed`, the numbers are the same on every system. `token` always asks the system.
- **Programs** get their arguments as a list, and no shell reads them. On Windows, where a program gets one
  text, they are quoted by the rules of its C library, and `.bat` and `.cmd` files are refused, as `cmd` has
  other rules. `run` gives the program files without a name instead of pipes.
- **Connections** use TCP. They and servers are numbers for the program, as open files are, so a closed one
  is an error and never another connection. A server listens on this computer alone unless told otherwise.
- **Maps** hash their keys with SipHash-1-3 and a secret that differs each time the program runs. ADR 0024 asked
  for this before programs talk to networks.
- Executables leave out the functions of the runtime that they do not use.

## Why

- With pipes, two programs can wait for each other forever, unless one reads and writes at the same time.
- Functions that a program calls all the time, such as `between`, do not fail: its limits can come in any order.
- A shell would turn a text from a user into a command.

## Consequences

- With the executables of today, which are not optimized, a million insertions and searches of numbers in a
  map take 0.58 s and not 0.43 s, and 300,000 of texts 0.30 s and not 0.19 s.
- The smallest program has 22,544 bytes on Linux, and had 88,008.
- A thread that waits for a connection wakes up ten times each second to see whether another closed it, as
  systems do not agree on waking it.
- What `run` keeps is written to the folder for temporary files.
- Nothing is encrypted. `https` needs a library for TLS, which is a dependency to decide on.
- Each connection served at the same time takes a thread. Lighter tasks are left for later.
