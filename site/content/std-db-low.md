# std.db at the low level

Reads and changes databases. Import it with `import std.db`. It has the same functions at the [high](std-db-high.md) and [medium](std-db-medium.md) levels. For now it opens [SQLite](https://sqlite.org), which keeps a database in one file. Firebird, PostgreSQL and MySQL come next, with the same functions.

| Function | Gives | |
| --- | --- | --- |
| [`db.open(address)`](#open-a-database) | `db.Connection` | Opens the database at an address such as `sqlite:shop.db` |
| [`db.open_from(variable)`](#open-a-database) | `db.Connection` | The same with the address in a variable of the system |
| `bank.run(sql, values)` | `i64` | Runs a statement and gives how many rows it changed |
| [`bank.query::<User>(sql, values)`](#rows-as-structs) | `db.Results` | The rows of a query, each as a struct |
| [`bank.rows(sql, values)`](#rows-by-column) | `db.Rows` | The rows of a query, to read by the names of their columns |
| [`bank.begin()`](#all-or-nothing) |  | Starts a transaction. `commit` keeps its changes and `rollback` undoes them |
| `bank.close()` |  | Ends the connection. This also happens by itself once nothing uses it |
| `db.none()` | `any` | Stands for `NULL` among the values |

All but `close` and `none` can [fail](errors.md), with the reason that the database gives.

```aion
levelDefine: low

import std.db
import std.string

struct Product {
    id: i64
    name: string
    price: decimal
}

fn main() throws {
    let bank: db.Connection = db.open("sqlite::memory:");
    bank.run("create table products (id integer primary key, name text, price numeric)");
    bank.run("insert into products (name, price) values (?, ?), (?, ?)", ["Pen", 2.5, "Lamp", 80]);

    for p in bank.query::<Product>("select * from products where price < ?", [50]) {
        println("{p.id} {p.name}: {p.price}");
    }
}
```

```output
1 Pen: 2.5
```

## Open a database

An address starts with the kind of database:

- `sqlite:shop.db` is a file, which is created if it is not there.
- `sqlite::memory:` is a database that only this connection has, and that ends with it.

`db.open(address, read_only: true)` opens it only for reading. The database itself then refuses every change, whatever a statement says, and a file that is not there is an error.

`db.open_from("SHOP_DB")` takes the address from a variable of the system, so that it does not have to be in the code. It also takes `read_only`.

SQLite is a library of the system. Windows and macOS have it, and so do most Linux systems. If it is missing, opening a database fails and tells what to install. If another program is writing to the same file, a statement waits up to 5 seconds for it.

## Values in a statement

Each `?` stands for a value, given in a list in the same order. Values never become part of the text of the statement, so what someone typed cannot change what it does. Do not put them in the text yourself.

| Value | In SQLite |
| --- | --- |
| Whole numbers and `bool` | `INTEGER`, with 1 for `true` |
| `f64` | `REAL` |
| [`decimal`](numbers.md#exact-decimals) | `INTEGER` or `REAL`, for up to 15 digits. More is an error, as SQLite has no exact fractions |
| `string` | `TEXT` |
| `list[u8]` | `BLOB` |
| `db.none()` | `NULL` |

One call runs one statement.

## Rows as structs

`bank.query::<User>(sql, values)` makes a struct from each row. Every field gets the column with its name, whatever its letters' case, and can be a number, a `bool` or a `string`. Other columns are left out. A missing column, a `NULL` or a value of another type is an error.

Rows are read one at a time, so a table does not have to fit in memory. `all()` gives all in a list, and `first()` gives the first one or fails if there is none.

```aion
levelDefine: low

import std.db
import std.string

struct City {
    name: string
    people: i32
}

fn main() throws {
    let bank: db.Connection = db.open("sqlite::memory:");
    bank.run("create table cities (name text, people int)");
    bank.run("insert into cities values (?, ?), (?, ?)", ["Porto", 231800, "Braga", 193300]);
    println(bank.query::<City>("select * from cities order by people").first());
    let cities: list[City] = bank.query::<City>("select * from cities").all();
    println(len(cities));
}
```

```output
City(name: "Braga", people: 193300)
2
```

## Rows by column

`bank.rows(sql, values)` needs no struct. Ask each row for a column by its name:

| Method | Gives | |
| --- | --- | --- |
| `row.int(name)` | `i64` | A whole number |
| `row.float(name)` | `f64` | Any number |
| `row.decimal(name)` | `decimal` | A number, or text that has one |
| `row.bool(name)` | `bool` | 0 or 1 |
| `row.string(name)` | `string` | Text, or a number as it is printed |
| `row.bytes(name)` | `list[u8]` | The bytes of a `BLOB` or text |
| `row.is_null(name)` | `bool` | Whether there is no value |

Reading a `NULL` fails. All but `bytes` and `is_null` take a second value to give in its place:

```aion
levelDefine: low

import std.db
import std.string

fn main() throws {
    let bank: db.Connection = db.open("sqlite::memory:");
    bank.run("create table stock (name text, amount int)");
    bank.run("insert into stock values (?, ?), (?, ?)", ["Pen", 12, "Lamp", db.none()]);

    for row in bank.rows("select * from stock") {
        println("{row.string("name")} {row.int("amount", 0)} {row.is_null("amount")}");
    }
    let total: i64 = bank.rows("select sum(amount) as total from stock").first().int("total");
    println(total);
}
```

```output
Pen 12 false
Lamp 0 true
12
```

A row can be read until the next one is. Keep what you need from it in variables. `columns()` of the rows gives the names of all columns.

## All or nothing

Between `begin` and `commit`, changes belong together. `rollback` undoes them, and so does closing the connection without a `commit`, or a program that ends:

```aion
levelDefine: low

import std.db
import std.string

fn pay(bank: db.Connection, from: string, to: string, amount: i64) throws {
    bank.begin();
    try {
        bank.run("update accounts set money = money + ? where name = ?", [amount, to]);
        bank.run("update accounts set money = money - ? where name = ?", [amount, from]);
        bank.commit();
    } catch error {
        bank.rollback();
        println(error);
    }
}

fn main() throws {
    let bank: db.Connection = db.open("sqlite::memory:");
    bank.run("create table accounts (name text, money int check (money >= 0))");
    bank.run("insert into accounts values ('Ana', 50), ('Leo', 0)");
    pay(bank, "Ana", "Leo", 80);
    pay(bank, "Ana", "Leo", 20);
    for row in bank.rows("select * from accounts") {
        println("{row.string("name")} {row.int("money")}");
    }
}
```

```output
SQLite: CHECK constraint failed: money >= 0
Ana 30
Leo 20
```

Many inserts are also much faster in one transaction.

## Good to know

- A connection belongs to the [thread](threads.md) that opened it. Open one in each thread that needs the database.
- SQLite checks foreign keys only after `bank.run("pragma foreign_keys = on")`.
- An error can have a part of the statement. The values are not in it, unless the database puts them there.
