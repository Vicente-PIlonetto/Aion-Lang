# ADR 0079: What only one system has, and the shell

Status: accepted

## Context

`std.os` has what Linux, macOS and Windows share (ADR 0066). Programs also need what only one of them has, such as the
registry, and to run a command as someone would type it, which `process.run` leaves out on purpose (ADR 0048).

## Decision

- **`std.os.linux` and `std.os.windows`** have what programs ask for the most: programs that run, signals, disks and
  settings of the kernel in one, the registry, disks and administrators in the other.
- **They compile on every system** and fail on the wrong one with an error that `try` handles. One program can then ask
  `os.name()` and use both, and someone on Linux can check what they write for Windows.
- **What Linux tells in files is read in Isimud.** Only signals need the runtime.
- **`process.shell(command)`** is a function of its own, not an option of `run`, so that the dangerous one is easy to
  find in a program. It uses `/bin/sh`, or the `cmd.exe` in the folder of the system, without the commands that the
  registry can add to each start of `cmd`.

## Alternatives

- **An error when the module is imported on another system.** It comes earlier, but a program for all systems would need
  parts that are only compiled on some, which the language does not have.
- **All of the C headers of each system**, as ADR 0066 had in mind. `isimud bind` already gives them to who needs them, and
  what it writes asks for `unsafe`.
- **PowerShell on Windows.** It starts far more slowly, and reads the same commands in another way.

## Consequences

- A program that uses such a module by mistake on another system only fails when it runs.
- `delete_key` refuses a key with others inside, so that one wrong name does not delete many programs' settings.
- macOS has no module of its own yet.
- The registry is tested in the CI on Windows, and on the others that each function fails as it should.
