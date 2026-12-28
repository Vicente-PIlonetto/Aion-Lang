# ADR 0069: Databases

Status: accepted

## Decision

`std.db` has one set of functions for all databases. The start of the address chooses which: `sqlite:shop.db`. Programs
change nothing else when they change databases, apart from their SQL.

- **The C library of the makers does the work.** Its functions are found when the first connection opens, as for
  OpenSSL. Programs build without it, and other programs do not need it. The runtime has a table of functions for each
  kind of database, so a new one changes neither the library in Isimud nor programs.
- **Values are apart from the statement**, in a list, for each `?`. There is no function that puts them in the text.
- **Reading only is up to the database.** SQLite opens the file without the right to write. Looking for words such as
  `delete` in a statement would miss some.
- **`NULL` is an error unless the program handles it**, with a value to use in its place or `is_null`. An empty text or a
  0 in its place would hide that something is missing.
- **Rows come one at a time.** A row knows its number and fails once another one was read.
- **A connection is an object with a `drop`.** It closes once nothing leads to it, rows included, and cannot go to another
  thread.
- **Exact numbers in SQLite.** It keeps fractions as `float`. A `decimal` of up to 15 digits comes back the same, and one
  with more is refused rather than rounded.

- **Firebird through its functions in C from before version 3**, the `isc_` ones. The newer interface is made of C++
  objects. Outside `begin`, each statement is a transaction of its own, as in the other databases. Reading only is an
  option of every transaction, which the server enforces.
- **Exact numbers in Firebird.** They go as whole numbers with a scale or as text, never as `float`. The runtime writes
  dates itself, as version 3 and later ones write them differently.

- **Several queries at once in PostgreSQL.** Its library has one at a time in each connection. Rows come one by one, and if
  another statement has to run, the rest goes into memory. A cursor in the server would need a transaction that the
  program did not ask for, and always reading everything would need memory for whole tables. Statements that change
  something run to their end at once, so that their errors are known.
- **Reading only in PostgreSQL.** Every statement is in a transaction that only reads, and in which a query already ran, as
  the server lets a program take that back until then. An option of the connection could be changed by a statement.

- **MySQL through its library or that of MariaDB**, whose functions and structures are the same. Only some numbers of options
  differ. Rows go into memory when another statement has to run, as with PostgreSQL. The statement that ended last stays
  prepared, as many run several times.
- **Transactions in MySQL.** The server ends one without a word at `create`, `drop` and the like, and undoes one whole after a
  deadlock. What came next would then be kept on its own. So the first are refused inside a transaction, and after the
  second everything is, until `rollback`.
- **Reading only in MySQL.** The server has transactions that only read, but some statements leave them. So the first word has
  to be one that reads, and the server refuses what still changes something, such as `with` before a `delete`.

Three things in the language came with it:

- `for` goes through an object that has `next`, which tells whether there is another value, and `item`, which gives it.
  Two methods need no type for "a value or nothing", which only classes have. The object is let go right after the loop.
- Methods can be given types, as functions can: `bank.query[User](...)`.
- The default of a parameter can be a list or map of plain values, as for fields.

## Alternatives

- **Drivers written in Isimud.** Each protocol is a large task, and the C libraries are tested by many programs.
- **SQLite inside the compiler.** Its source is larger than the runtime, and the other databases could not do the same.
- **`rows` with a type left out in `query`.** The result would have methods that depend on it.

## Consequences

- A library that is missing shows only when the program runs. The error tells what to install.
- Each `row.int(...)` allocates its second value, also when it is left out.
