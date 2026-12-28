# Changelog

## Unreleased

**AION is now called Isimud**, after the messenger of the Sumerian god Enki, who has two faces (ADR 0084). The command
is `isimud`, files end in `.izu`, and a project has `isimud.toml` and `isimud.lock`. Variables of the system begin with
`ISIMUD_`, and the installation is in `~/.isimud`. `aion update` brings this version, and the compiler says what to
rename in a project of before. [The page about the name](https://vicente-pilonetto.github.io/Isimud/name.html) has the
details.

### Added

- `import python.numpy` uses a module of Python as if it were one of Isimud: calls, attributes, indexes, operators and
  `for`. It runs in the Python of the computer, 3.8 or newer. A type, as in `total: int = numpy.sum(x)`, makes a value
  of Isimud from what it gives (ADR 0080).
- `std.python` runs lines of Python, and names the type of its values, `python.Object`.
- `import javascript.lodash` does the same for JavaScript and TypeScript, with the Node of the computer, 20 or newer:
  its modules, packages of npm and the `.js` and `.ts` files of the program. `await` waits for a promise, and
  `std.javascript` runs lines of JavaScript (ADR 0081).
- `isimud add python.numpy` and `isimud add javascript.lodash` install packages with pip and npm for the project, and note
  them in `isimud.toml`. `python.lock` and `javascript.lock` keep the versions the same for everyone (ADR 0082).
- `std.vytra` makes programs with windows on Linux, Windows and macOS, drawn with Vytra UI: texts, buttons, fields,
  checkboxes, choices, tabs, sidebars, lists, badges, progress, modals, toasts, cards and themes. A program tells what the
  window shows with the data it has, and the window changes only what is different. It can ask for files and folders, and
  a thread can show how far a long task is. Corners are straight, and surfaces are see-through only with `glass`. Tests
  press its buttons without a window (ADR 0083).
- A function without a name can be an assignment at the high level, as in `fn(text): self.name = text`, or an `append` to
  a list.
- `isimud update` shows its steps with a bar, the time and where to read what is new, in the colors of the welcome
  screen, between the two faces of Isimud: one looks at the old version and the
  other at the new one. Outside a terminal it writes the same as before.
- A use of Python or JavaScript whose failure nothing handles is one error with the name of the language, instead of
  several about functions of the library.
- The documentation has a guide about [libraries of other languages](https://vicente-pilonetto.github.io/Isimud/other-languages.html).
- Reserved words can be the names of members and of arguments, as in `re.match(...)`.
- At the low level, `own []T` and `own *T` are owners, which free their memory by themselves, and `ref` lends a value to
  a function. The compiler refuses to use what was given away and to change what is lent, so none of it needs `unsafe`
  (ADR 0074).
- `isimud convert main.izu --to low` writes a file at another level, with the types that the compiler found. The program does
  the same as before, or the file stays as it was. The VS Code extension has a command for it (ADR 0077).
- `process.shell("ls | wc -l")` runs a command in the shell of the system, `sh` or `cmd` (ADR 0079).
- `std.os.linux` has the programs that run, signals, disks, the load and the settings of the kernel, and `std.os.windows`
  the registry and the disks. A program that uses them compiles on every system (ADR 0079).
- `char`, one character of Unicode as in `'a'`, at the medium and low levels. `text.chars()` gives those of a text
  (ADR 0075). `char` can no longer name a variable at these levels.
- `memory.own`, `new`, `take`, `release` and `adopt`, for owners.
- The compiler finds memory that is used after `memory.free` or freed twice, and addresses of variables that are gone
  (ADR 0074).
- Warnings, for what may be wrong. The first are for memory that nothing frees or that only some paths have freed.
  `--strict` makes `check`, `build`, `run` and `test` fail if there are any.
- Editors add the missing `import` of a module of the library, with a quick fix or a suggestion, and put `else` and the
  like in their place as you type them.
- `std.db` opens SQLite databases, and those of Firebird, PostgreSQL and MySQL servers: rows as structs or by column, values apart from the statement,
  transactions and connections that can only read (ADR 0069).
- `import language.portuguese` and `import language.spanish` give a file its reserved words in that language, such as
  `enquanto` and `mientras`, to teach with (ADR 0070).
- The documentation can be read in Portuguese and Spanish, except the roadmap, this file and the design decisions.
  A switch shows its examples with the reserved words of that language.
- Functions are values: `fn(x): x + step` has no name and a copy of each variable it uses, and `fn int(int)` is the type
  of one, for parameters, variables and fields (ADR 0072).
- `people.sort(by: fn(p): p.age)` sorts by what a function gives, as `sorted` does.
- `isimud bind sqlite3.h` writes the declarations of a C header in Isimud: functions, structs, enums and constants (ADR 0073).
- `isimud build --emit-asm` writes the assembly of a program for the processor.
- Errors in programs can be in Portuguese and Spanish: those of a file with reserved words in that language, or all of
  them with `ISIMUD_LANGUAGE` (ADR 0071).
- The VS Code extension speaks Portuguese and Spanish too. `isimud.language` chooses one.
- `for` goes through objects with the methods `next` and `item`, one value at a time (ADR 0069).
- Methods can take types of their own, as in `bank.query[User](sql)`, and a parameter can have `[]` or `{}` as default.
- `decimal`, a number of up to 38 digits that keeps them exactly, as prices need (ADR 0067), and `math.round_to`.
- Arguments can have the names of their parameters, as in `greet("Ana", loud: true)` (ADR 0068).
- `build[User](source)` makes a struct, reading each field by its name (ADR 0068).
- `std.os`, the same on Linux, macOS and Windows: the name and version of the system, processors, memory, the user and
  their folders, permissions, links, and a way for programs to finish their work after Ctrl+C (ADR 0066).
- `env.set` and `env.remove` change variables of the system, and `io.is_link` finds links.
- `isimud build --small` makes executables that take little room (ADR 0065).
- `isimud profile` runs a program and notes what it does most, and `isimud build --release --profile` makes that faster.

### Changed

- Large programs are compiled in parts at the same time, and the parts that did not change are kept (ADR 0065). With
  `--release` and `--small`, this needs Linux and `lld`.
- Strings take 8 bytes less, and often 16 (ADR 0064). A string can have up to 32 GiB.
- Maps are faster, most of all with `--release`: counting a million numbers takes a quarter less time than in 0.9
  (ADR 0062).
- Changing a number in a map, as in `counts[word] += 1`, looks for the key once. Programs that count take up to a tenth less
  time (ADR 0078).
- Changing several fields of the structs in a list checks the list once instead of each time. `nbody` takes a fifth less
  time (ADR 0076).
- Functions borrow what they only read, and loops borrow the elements they go through, so that fewer references are
  counted. Calling the methods of many objects takes an eighth of the time it took in 0.9 (ADR 0063).
- The benchmarks also have a graph, objects of several classes and files, compare with C++ and with Rust that checks
  overflow, and show how much the runs differ.

### Fixed

- A class can have a method of its own called `append`.
- The commands that install the VS Code extension work from any folder.
- `isimud update` and `install.sh` build next to the installation, so they no longer fail when the folder for temporary
  files is small.
- In high-level files, a line in brackets can begin with `for`, `if` or `else`, as in a list made with `for` over several
  lines.
- At the medium and low levels, the methods of an object made with its type, as in `Stack[i32]().push(10)`, take values of
  that type.
- An `import` that an editor adds goes after the `namespace` of the file, and no longer before it.

## 0.9.0

The first release. It has all of what was made until now.

### Added

- Releases for Linux on x86_64, macOS on Apple silicon and Windows on x86_64. Installing one needs no Rust, and
  `aion update` gets the next (ADR 0061).
- `aion-setup.exe`, a graphical installer for Windows, in English and Portuguese.
- On Windows, `aion` finds clang where LLVM installs it, also when it is not in `PATH`.
- `assert(condition)`, at all levels, ends the program if something is not true, and shows both sides of a comparison
  (ADR 0056).
- `aion test` runs the functions whose names start with `test_`, each in a process of its own.
- `aion fmt` writes files with the usual spaces and indentation, and `aion fmt --check` finds those that need it
  (ADR 0057). The VS Code extension uses it for *Format Document*.
- Debuggers can stop at the lines of a program and show its variables, unless it was built with `--release`.
  On Linux, `aion debug` opens it in gdb, where strings, lists and maps show what is in them (ADR 0060).
- Packages: a project can use others, from folders or Git repositories, with `[dependencies]` in `aion.toml`. `aion add`
  and `aion remove` change them, `aion fetch` downloads them, and `aion.lock` keeps their commits (ADR 0059).
- `aion new --lib` makes a library, which other projects import by its name.
- `aion.toml` lists the C files and Rust crates of a project, and AION builds what changed. `aion clean` deletes it.
- `aion lsp`, a language server for any editor: errors, suggestions, types on hover, definitions, references, an
  outline and formatting (ADR 0058). The VS Code extension now uses it for all of these.
- `switch` at all levels, `do` with its `while` at the end, and names for loops that `break` and `continue` can use
  (ADR 0052).
- Cases take ranges, as in `1..=9`, and conditions, as in `n if n > 9`. `match` can stand where a value goes.
- `for field in fields(item)` goes through the fields of a struct or object, with `field.name` and `field.value`, and
  `type_name(value)` gives the name of a type. The compiler resolves both (ADR 0054).
- `const` outside types, and `const fn` for functions that can also run while compiling. The program has only the
  result (ADR 0053). A constant can be the length of an array and a pattern of `match` and `switch`.
- `else` after a `for`, `while` or `do` of high-level files runs unless a `break` ended the loop.
- `--release` for `aion build` and `aion run` optimizes the program together with the runtime. All checks stay
  (ADR 0050).
- [Benchmarks](benchmarks/README.md) against C, Rust, Go and Python, and limits for them in CI.
- `std.time`, with the clock, `sleep`, and dates that can be read, written and compared (ADR 0048).
- `std.random`, with numbers, choices, shuffled lists, seeds, and tokens that nobody can guess.
- `std.path`, which takes paths apart and joins them.
- `std.process`, which runs other programs with their arguments as a list, and ends the program with a code.
- `std.net`, with connections and servers over TCP.
- `net.connect_secure` encrypts a connection with the TLS of the system, and always checks who the other side is
  (ADR 0055).
- `std.http`, which gets and sends over `http` and `https`, and writes files with `http.download`.
- `string.from_bytes` at the low level gives the text of bytes.
- `std.io` creates, renames, copies and deletes folders and files, and lists all that is in a folder with `walk`.
- `env.get` and `env.has` read variables of the system.
- `aion check` and `aion complete` take every file that an editor has open with `--open-files`.
- Threads: `task = async load(path)` runs a call in another thread, and `await task` gives its result or its
  error. Threads get copies of what they are given. `Shared(0)` holds a value that `lock n in total` gives to one
  thread at a time, and `Channel[int]()` takes values from one thread to another. The compiler rejects a thread
  that uses a variable outside functions which can change (ADR 0047).
- `std.math`, with roots, powers, logarithms, angles, rounding, `gcd`, `factorial` and more, and constants such as
  `math.PI`.
- `aion init` and `aion new` make a project, with an `aion.toml`, a first program and a `.gitignore`. In a project,
  `aion run`, `build` and `check` need no file (ADR 0046).
- `a, b = b, a + b` in high-level files gives values to several variables at once. All values are
  evaluated before any variable changes.
- The `for` of C, as in `for i: i32 = 0; i < 10; i += 1 { }`, also with several variables or parentheses. In
  high-level files it is `for i = 0; i < 10; i++:`.
- `i++` and `i--` as statements.
- The operators `&`, `|`, `^`, `~`, `<<` and `>>` on integers, and `&=` and the like, at all levels.
- `var x: i32` without a value. The compiler makes sure that it has one before it is read.
- `fn i32 f(n: i32);` declares a function that the file defines later, as in C.
- `var n: i32 = io.input("? ").parse()`: `parse` finds the type, also at medium level.
- `for key, value in map`, and `for index, item in items`, which high-level files write as
  `for index, item in enumerate(items)`.
- `Node?` is a `Node` or `null`, for classes at all levels. Fields of such a type need no value, and using a
  `null` as an object ends the program with its place (ADR 0041).
- Tuples, as in `(1, "a")`, of the type `(int, string)`, at all levels. A function can give several values:
  `return low, high` and `low, high = f(items)` in high-level files, `let (low, high) = f(items)` below.
  They are compared and sorted by their first value, then the next (ADR 0043).
- `for (a, b) in pairs`, `for i, (a, b) in enumerate(pairs)`, and in high-level files `for a, b, c in items`.
- `enumerate`, `zip` and `ages.items()` give lists of tuples, and lists have `index` and `count`, in high-level files.
- Classes that take types can extend others and be `abstract`, as in `class Stack[T](Container[T])`. Interfaces
  can take types, as in `interface Comparable[T]` (ADR 0044).
- `fn largest[T: Comparable[T]](items: list[T])` says what a type has to be. `+` asks for several interfaces.
- Tuples can be the keys of maps, as in `grid[(x, y)]`.
- Objects that lead back to themselves, such as a parent and its child, are freed and their `drop` runs. A
  collector looks for them on the way and at the end of the program (ADR 0045).
- `while true` without a `break` needs no `return` after it.
- `examples/algorithms`: sorting, graphs, trees, text, dynamic programming and more, all tested.
- `fn init(self, ...)` of a class gives a new object its values, as in `Account("ana")`. The compiler makes sure
  that it gives all of them, and that `super.init(...)` runs. If it fails, only the parts that were finished
  are dropped (ADR 0042).
- Fields can have a default, as in `log: list[string] = []`. Each value gets its own.
- Functions of a type, without `self`, as in `Account.open("ana")`, and constants, as in `const LIMIT = 10`.
- `private` in a type is for that type alone, `protected` for the classes that extend it too, and without a word
  the whole file can use a member. Before, `private` was the same as no word.
- `abstract class` and `abstract fn`, for classes that leave methods to those that extend them.
- Variables outside functions in medium- and high-level files, which all functions of the file share. In a
  high-level file, a function writes `global count` before it gives one another value. Using one before it
  has a value is an error (ADR 0040).
- `a if condition else b`, `[x * x for x in items if x > 0]` and `{k: v for ...}` at all levels.
- `text[0]`, `text[1..3]`, `len(text)`, `for letter in text` and `"a" < "b"`.
- `a ** b` at the high and medium levels.
- In high-level files: `0 <= x < 10`, `items[::-1]`, `[0] * 3`, `println(a, b)`, `while items:`, `int` and `float`
  in one operation, and the functions `abs`, `chr`, `list`, `max`, `min`, `ord`, `reversed`, `round`, `sorted`,
  `sum`, `enumerate` and `zip` (ADR 0039).
- `code`, `from_code` and `repeat` in `std.string`.
- Objects as errors: `raise NotFound(what: "x")`.
- `x in items` and `x not in items` in high-level files, for lists, maps and strings.
- High-level files pass their integers to other levels without converting them. A number that does not
  fit is a panic.
- `fn drop(self)` in a class runs by itself once nothing leads to an object, as to close what it has open.
- Classes, at all levels. Variables share an object instead of copying it, and methods can change it:
  `self.count += 1`. A class can extend another one, replace its methods and call them with `super`,
  and have interfaces: `class Dog(Animal, Named)`.
- Interfaces: methods that several types have. A struct or enum names its interfaces, as in
  `struct Circle(Shape)`, and a `list[Shape]` holds values of all of them.
- Methods: functions inside a struct or enum that take `self`, at all levels, as in
  `fn area(self) -> float` and `fn float area(self)`. They are called with `circle.area()`.
- `any`, a type that holds a value of any other type, at all levels: `fn any pick(n: int)`,
  `list[any]`. A `match` finds out what is in it, as in `int as n => ...`.
- Structs, enums and functions that take types, at all levels: `struct Box[T]`, `enum Maybe[T]` and
  `fn first[T](items: list[T]) -> T`. Calls seldom write the types, as the values tell them, and
  can: `first[int](items)`, `Maybe[int].None`.
- High-level files take more of what Python has: `range(10)`, `range(2, 5)` and `range(10, 0, -1)`
  in a `for`, `str(x)`, text in single quotes, and the functions of `std.string` as methods, as in
  `name.upper()` and `", ".join(items)`, without an import.
- The site changes pages without loading them whole: the mark of the tab and level moves, the text comes in, and a
  slow page shows its shape first. Computers with little memory or slow frames get fewer effects, which the
  menu of themes can also turn on and off. Scrollbars have the colors of the site.
- Lessons on the site about tuples, classes, interfaces, types that take types and `any`, for each level, and
  activities about objects.
- Activities on the site, under Learn, with questions that the page checks, hints and solutions.
- More programs in `examples`, for each level. The site shows them all, and runs them when it is
  built.
- Programs without an operating system: `aion build --target x86_64-none` and `aarch64-none`, with
  assembly files and linker scripts in `from`. `examples/kernel` has a kernel for each, which
  start in QEMU.
- Variables outside functions in low-level files, as in `var ticks: u64 = 0`. A `var` needs
  `unsafe`, and a `let` does not, unless it has a view.
- `asm` in low-level files runs instructions of the processor, with values in registers.
- `memory.read_volatile` and `memory.write_volatile`, for the registers of devices.
- `extern "C" section ".text.boot" fn` puts a function in a section.
- `aion update` gets the newest version and installs it, on Linux, macOS and Windows. `aion update
  --check` only looks for one.
- Low-level files call functions of C, declared in a block `extern "C"`, and pass them pointers to
  functions. `from "shapes.c"` builds that C file with the program, and also takes built libraries,
  such as one written in Rust, and names of libraries of the system.
- `public extern "C" fn` makes a function that C can call, and `aion build --shared` makes a library
  of them.
- Pointers in low-level files: `*T`, `&x`, `*p`, `p[i]` and `null`. Using what they lead to needs an
  `unsafe` block, and doing so through `null` stops the program with its line.
- `std.memory` for low-level files, to take memory and give it back: `alloc::<T>(count)`,
  `try_alloc`, `free`, `resize`, `copy` and `size_of::<T>()`.
- Arrays of a fixed size, `[T; n]`, and views, `[]T`, in low-level files. Both check their indexes.
  `b"text"` is a view of the bytes of a text.
- `std.io` reads and writes files piece by piece in low-level files, with bytes in memory of the
  program: `open`, `create`, `append`, `read`, `write`, `close`, `stdin` and `stdout`.
- `unsafe fn` for functions that only an `unsafe` block can call.
- `defer` in low-level files, which runs a statement when its block ends, however it ends.
- The site has one tab to learn the language and one for the libraries. Both only list the pages of
  the level chosen at the top.
- Medium and low files write the type of a result before the name of the function, as in
  `fn int area(side: int)`, instead of `-> int` after it.
- `private` before functions, structs, enums and fields, which is what they are without `public`.
- The documentation teaches each level on its own: every lesson exists for high, medium and low,
  with its examples written and run at that level.
- The VS Code extension suggests what fits while you type: variables, functions, fields, methods,
  variants, modules, types and keywords. They come from the new command `aion complete`.
- Maps, as in `{"ana": 30}`, with the type `map[string, int]`: `m[key]`, `get`, `contains`,
  `remove`, `clear`, `keys`, `values`, `len` and `for key in m`.
- Errors with a type: `raise` accepts structs and enums, and `except NotFound as error`
  handles only those.
- `print`, `println` and `string` write structs and enums, as in `Point(x: 1, y: 2)`.
- Parameters with a default, as in `fn greet(name: string, greeting: string = "Hello")`.
- `std.io`: `input`, which writes a question and reads the answer, `delete_file` and
  `list_folder`.
- `f32`, `i128` and `u128`.
- `aion` without arguments shows the emblem, the version, the system and the commands, and
  `aion about` shows the license and links. Both adapt to the width, the colors and the encoding
  of the terminal, and respect `NO_COLOR`.
- The documentation site uses Vytra UI, with a choice of dark, light and OLED themes.
- The official logo, with icons for Windows, macOS, Linux and VS Code, and `BRANDING.md`.
- `==` and `!=` for structs and enums, also inside lists, where `contains`, `find` and `remove`
  now accept them.
- `+` and `+=` join lists.
- `finally`, whose block runs however a `try` ends.
- `std.env` with `args`. `aion run` gives the program what follows its file.
- Low-level files name the size of numbers (`i32`, not `int`) and convert as in Rust, with
  `x as u8` and `text.parse::<i32>()`.
- Lists: `insert`, `pop`, `remove`, `sort`, `reverse`, `clear`, `contains`, `find`, slices as in
  `items[1..3]`, or `items[1:3]` in high-level files, and `==`.
- `std.string`: `length`, `find`, `contains`, `starts_with`, `ends_with`, `slice`, `split`,
  `join`, `replace`, `trim`, `upper` and `lower`. Medium and low files now need it to use
  strings, except to print, throw or pass on a text.
- `println` writes a value and ends the line. `print` no longer ends it.
- `std.io`, the first module of the standard library: `read_line`, `read_file`, `read_lines`,
  `write_file` and `append_file`.
- `int("42")`, `float("1.5")` and the other number types convert text, which can fail.
- A part of the documentation for libraries.
- Errors that a program can handle: `try`, `except` and `raise` in high-level files, and `try`,
  `catch`, `throw` and `throws` in the others.
- Lists, as in `[1, 2]`: elements, `append`, `len`, `for item in items`, and copies by value.
- In high-level files, `/` gives a `float`, and `//` and `%` round down, as in Python.
- High-level functions can leave out the types of parameters, to take values of any type.
- One page with the syntax of each level.
- A VS Code extension that colors the code, shows errors while typing and runs files.
- `aion check` can print errors as JSON (`--json`), read the text from standard input
  (`--stdin`) and accept files without `main` (`--module`).
- Installers for Linux, macOS and Windows that add `aion` to `PATH` and can remove it.
- Levels: a file is written with indentation like Python (`levelDefine: high`, the default), with
  braces (`levelDefine: medium`), or with braces and every type written (`levelDefine: low`).
- Result types of high-level functions are found from their first `return`.
- Enums whose variants hold values, and `match`, which must cover every case.
- A documentation site, whose examples are compiled and run when it is built.
- Structs: `Point(x: 1, y: 2)`, fields that can be read and changed, and copies by value.
- Programs of several files: `import` with `as` and with a list of functions, and `public`
  functions.
- Windows support, tested in CI.
- Endless recursion panics and names the function instead of crashing.
- Strings built at run time: `+`, `+=`, `==`, `!=`, `string(x)` and interpolation, as in
  `"Hello, {name}"`. Their memory is managed by reference counting.
- `float`, integers from 8 to 64 bits, signed and unsigned, and explicit conversions.
- `for` over ranges of `int`, and compound assignment such as `+=`.
- `if`, `else`, `while`, `loop`, `break` and `continue`, with block scopes.
- Variables with `let` and `var`, and assignment.
- Function parameters, results and `return`.
- `aion build`, `aion run` and `aion check`, plus `--emit-llvm`.
- Lexer with nested comments, integers in four bases and string escapes.
- Parser with error recovery and optional semicolons.
- Type checking for `int`, `bool` and string literals.
- Native code generation through LLVM IR and clang.
- Panics with source locations for overflow and division by zero.
- Error messages with file, line, column, snippet and hints.
- Grammar specification for v0.1.

### Changed

- Lists and arrays whose values are all written in the program are part of the executable, and are no longer made each
  time they are used.
- `items = change(items)` no longer copies the list, and neither does returning a variable.
- Building takes about a third of the time, as the compiled runtime is kept.
- Maps find keys faster, and hold at most 2^31 of them.
- Programs with many objects are faster, as comparing them counts no references and freed memory is used again.
- `[x] * n` makes the list at once, in half the memory, and high-level indexes that are never negative cost less
  (ADR 0051).

### Fixed

- A `const fn` that uses something with an error, such as a constant of an unknown type, only shows that error. It ended
  the compiler when a constant called it.
- A file that ends right after `case 6` of a `switch`, or after the comma of `for a: i32 = 0,`, is an error. It ended
  the compiler without a message.
- A default that needs itself, as in `fn f(x = f())`, is an error. It ended the compiler without a message.
- `let (a, b) = f()` outside functions works in medium-level files, and is a clear error in low-level ones. Both
  ended the compiler.
- AION needs clang 18 or newer and refuses older ones, which place `i128` where C does not look for it.
- Programs compile again on systems with an older glibc.
- `bool` values reach the runtime as C expects them on every processor.
- A function with large variables reports a stack overflow and no longer crashes.
- `aion run` gives the whole code of a program on Windows.
- `aion --version`, `aion help` and repeated options reject what they used to ignore.
- Errors line up under text with wide characters, such as Japanese or emoji.
- The VS Code extension sees changes in imported files that are not saved, and runs a file in its folder even
  without an open project.
- The message of a panic or an unhandled error could be missing on Windows when it went to a file or another
  program.
- Programs show accents and other letters correctly on a Windows console.
- A carriage return without a line feed is reported clearly.
- Error messages no longer print control characters from the source.
