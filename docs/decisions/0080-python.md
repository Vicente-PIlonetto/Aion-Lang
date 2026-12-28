# ADR 0080: Python, in a process of its own

Status: accepted

## Context

Programs should be able to use what exists in Python, as the [roadmap](../roadmap.md) asks for before the first stable
version. ADR 0014 planned to put Python inside the process of the program, through its C interface. That needs a shared
library, which many installations do not have: the Python of `uv` and those built by hand are often a single program.
It also needs a version chosen while compiling, and an error in a module written in C ends the whole program.

## Decision

- **`import python.numpy` reads as the import of any other module.** `python.` comes before the name of the module as
  Python knows it. A folder or a dependency named `python` comes first.
- **Python runs in a process of its own**, which starts with the first use and ends with the program. The two talk
  through a socket, or pipes on Windows. A program that imports Python and never uses it does not start it.
- **The Python is the one of the user**: `ISIMUD_PYTHON`, then that of the virtual environment in use, then `python3` or
  `python`. It has to be 3.8 or newer, and sees the packages installed there.
- **What Python gives is a `python.Object`**, which stays in Python. The program has a number for it, and tells Python
  when nothing leads to it any more. Small numbers and `bool` come along with it, so that reading one needs no message.
- **It becomes a value of Isimud where the type is known**, as in `total: int = numpy.sum(x)`. The change is strict: a
  text does not become a number, and 300 does not fit in `u8`. `int(x)`, `float(x)` and `str(x)` change as Python does.
- **Everything else is asked of Python**: attributes, calls, indexes, operators, `for`, `len`, `in`. At the high level
  `sum`, `max`, `sorted` and the like are those of Python if they get one of its values.
- **Lists of numbers go as one block of bytes**, not one by one.
- **An exception of Python is an error of Isimud**, with its name and message, that `try` handles.

## Alternatives

- **Python inside the process.** A call takes well under a microsecond instead of about ten, but only for those whose
  Python has the library, and with its lock and its failures in the program. It can come later for the same syntax.
- **Declaring the types of each function** before it is used. It finds mistakes earlier, and nobody would do it for a
  call to `json.loads`.
- **Only a function that runs a text of Python.** It exists, as `python.run`, but texts have no colors, no completion and
  no safe way to put a value in them.

## Consequences

- A call costs a round trip between two processes: 13 µs where it was written, of which 6 are the system's. A loop over
  the elements of an array should be one call of the library instead. A million `float` go there in 0.07 seconds.
- Mistakes in names and types of Python are found when the program runs.
- Threads share one Python, which answers one at a time.
- The process is not a sandbox: what Python runs has the rights of the program.
- A program without an operating system cannot use it.
- Isimud functions cannot be given to Python yet, nor structs and classes.
