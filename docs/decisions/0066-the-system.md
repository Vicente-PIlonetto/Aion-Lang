# ADR 0066: The system

Status: accepted

## Decision

`std.os` has what Linux, macOS and Windows share. What only one of them has comes later in modules of its own, such as
`std.os.windows`, made from the C headers of that system.

- **Variables** are changed in `std.env`, which already reads them. The runtime reads and changes them one thread at a
  time, but C libraries do not wait for that, so the documentation asks to do it before the first thread.
- **Folders** follow the rules of each system: the variables `XDG_*` on Linux, `Library` on macOS and `AppData` on
  Windows. Paths have `/` everywhere, as in `std.path`.
- **Permissions** are questions and changes that mean the same everywhere: may this program read, write or run
  something. The nine bits of Unix are not here. What a system cannot do is an error and does not pass silently, as
  `set_runnable` on Windows.
- **Signals** are a question too. After the first `should_stop`, Ctrl+C and the like set a flag, and a second time they
  end the program. A signal that the program was started to ignore stays ignored.

## Alternatives

- **A function that runs when a signal comes.** It would interrupt the program anywhere, also while it changes a list or
  the count of an object, and almost nothing is allowed there.
- **An error thrown at the next step**, as in Python. Any line could then fail, which the levels that name what
  throws could not show.

## Consequences

- What waits for the keyboard or a connection does not notice that it should stop.
- `isimud run` gets Ctrl+C from the terminal as well and ends before the program does.
