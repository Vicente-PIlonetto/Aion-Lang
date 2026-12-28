# std.db at the low level

Reads and changes databases. Import it with `import std.db`. It has the same functions at the [high](std-db-high.md) and [medium](std-db-medium.md) levels. It opens [SQLite](https://sqlite.org), which keeps a database in one file, and servers of [Firebird](https://firebirdsql.org) 3 to 5, [PostgreSQL](https://www.postgresql.org) and [MySQL](https://www.mysql.com).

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

```isimud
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
- `firebird://ana:secret@host/shop` is a database of a [Firebird](#firebird) server.
- `postgres://ana:secret@host/shop` is a database of a [PostgreSQL](#postgresql) server.
- `mysql://ana:secret@host/shop` is a database of a [MySQL](#mysql) server.

`db.open(address, read_only: true)` opens it only for reading. The database itself then refuses every change, whatever a statement says, and SQLite does not create a file that is not there.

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

```isimud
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

```isimud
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

```isimud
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

## Firebird

An address has the user, the password, the server and the database, which is a name that the server knows or a path there:

- `firebird://ana:secret@host/shop` has the name `shop`, from the `databases.conf` of the server.
- `firebird://ana:secret@host:3051//data/shop.fdb` has another port and the path `/data/shop.fdb`, so there are two `/`.
- `firebird://ana:secret@host/C:/data/shop.fdb` has a path on Windows.

Letters with a meaning in an address are written with `%`, such as `%40` for `@` and `%2F` for `/` in a password. An error never shows the password. It is safer in a variable of the system, for `open_from`.

The program needs the client library of Firebird: `libfbclient2` on Debian and Ubuntu, `libfbclient` on Arch Linux, and `fbclient.dll` on Windows, which comes with Firebird. If it is elsewhere, put its path in the variable `ISIMUD_FIREBIRD_LIBRARY`. The database has to exist already. A client library of version 3 works with newer servers, but not with the types that came in version 4: `INT128`, `DECFLOAT`, `NUMERIC` with more than 18 digits and time zones.

| In Firebird | Read with |
| --- | --- |
| `SMALLINT`, `INTEGER`, `BIGINT` | `int`, `float` or `decimal` |
| `NUMERIC`, `DECIMAL`, `INT128`, `DECFLOAT` | `decimal`, with every digit |
| `FLOAT`, `DOUBLE PRECISION` | `float` |
| `BOOLEAN` | `bool` |
| `CHAR`, `VARCHAR`, `BLOB SUB_TYPE TEXT` | `string`. The spaces that fill up a `CHAR` are left out |
| `DATE`, `TIME`, `TIMESTAMP` | `string`, as in `2027-01-31 10:20:30.0000` |
| Those with a time zone | `string`, as the server writes them |
| `BLOB`, and text with the character set `OCTETS` | `bytes` |

Values go the same way, so a date is given as `"2027-01-31"`. Arrays are not supported.

- Outside `begin`, each statement is a transaction of its own, which ends with its last row or when the rows are let go. Inside, `commit` and `rollback` also end the rows that are being read.
- Transactions see what others have committed. A statement waits up to 5 seconds for another transaction, and then fails.
- Older versions of Firebird may work, but are not tested.

## PostgreSQL

An address has the user, the password, the server and the name of the database. `postgresql://` is the same:

- `postgres://ana:secret@host/shop` uses the usual port, and `host:5433` another one.
- `postgres://ana:secret@host/shop?sslmode=verify-full` also checks that the connection is encrypted and that the server is the right one. Without `sslmode`, it is encrypted if the server can, but nothing is checked. No other option can be in an address.

As with Firebird, letters with a meaning are written with `%`, and an error never shows the password. What is left out, such as the password, can come from the [variables of PostgreSQL](https://www.postgresql.org/docs/current/libpq-envars.html).

The program needs `libpq`, the client library: `libpq5` on Debian and Ubuntu, `postgresql-libs` on Arch Linux, `brew install libpq` on macOS, and `libpq.dll` on Windows, which comes with PostgreSQL. If it is elsewhere, put its path in the variable `ISIMUD_POSTGRES_LIBRARY`.

| In PostgreSQL | Read with |
| --- | --- |
| `smallint`, `integer`, `bigint` | `int`, `float` or `decimal` |
| `numeric` | `decimal`, with every digit, up to 38 |
| `real`, `double precision` | `float` |
| `boolean` | `bool` |
| `bytea` | `bytes` |
| Any other, such as `text`, `date`, `timestamptz`, `uuid`, `jsonb` and arrays | `string`, as PostgreSQL writes it. The spaces that fill up a `char` are left out |

- The server decides the type of each `?` by what is around it. If it cannot, write it, as in `cast(? as int)`.
- The operators of PostgreSQL that have a `?` are written with two, so `data ?? 'name'` asks whether `data` has `name`.
- After an error in a transaction, PostgreSQL refuses everything until `rollback`, and a `commit` is an error. To go on, use `savepoint`.
- Rows come one by one. If the program runs another statement before it has read them all, the others go into memory. Rows that nobody reads still come from the server, so use `limit` when you need only a few.
- A statement waits up to 5 seconds for what another transaction locked, and then fails.

This was tested with versions 14 and 18.

## MySQL

An address has the user, the password, the server and the name of the database:

- `mysql://ana:secret@host/shop` uses the usual port, and `host:3307` another one. The connection is always over the network, also with `localhost`.
- `mysql://ana:secret@host/shop?ssl-mode=verify_identity&ssl-ca=/etc/shop/ca.pem` also checks that the connection is encrypted and that the server is the right one, whose certificate the file vouches for. `ssl-mode` can also be `verify_ca`, `required`, `preferred` or `disabled`. Without it, the connection is encrypted if the server can, but nothing is checked. No other option can be in an address.

As with the other servers, letters with a meaning are written with `%`, and an error never shows the password.

The program needs the client library of MySQL 8 or newer, or that of MariaDB, which works like it: `libmysqlclient21` or `libmysqlclient24` on Ubuntu, `libmariadb3` on Debian, `mariadb-libs` on Arch Linux, `brew install mysql-client` on macOS, and `libmysql.dll` on Windows, which comes with MySQL. If it is elsewhere, put its path in the variable `ISIMUD_MYSQL_LIBRARY`.

| In MySQL | Read with |
| --- | --- |
| `TINYINT` to `BIGINT`, `YEAR`, `BIT` | `int`, `float` or `decimal`. Of `BIGINT UNSIGNED`, only `decimal` has every number |
| `BOOLEAN`, which is a `TINYINT` | `bool` or `int` |
| `DECIMAL` | `decimal`, with every digit, up to 38 |
| `FLOAT`, `DOUBLE` | `float` |
| `BINARY`, `VARBINARY`, `BLOB` | `bytes` |
| `DATE`, `TIME`, `DATETIME`, `TIMESTAMP` | `string`, as in `2027-01-31 10:20:30` |
| `CHAR`, `VARCHAR`, `TEXT`, `JSON`, `ENUM`, `SET` | `string` |

- MySQL has no `returning`. After an `insert`, `select last_insert_id() as id` gives the number that `auto_increment` made.
- **MySQL ends a transaction by itself** at `create`, `alter`, `drop`, `truncate` and others that change more than rows. Between `begin` and `commit` these are an error, so that `rollback` always undoes everything. A procedure that does it is not noticed.
- If two transactions wait for each other, the server undoes one of them whole. Its statement fails, and so does everything after it until `rollback`.
- A value that does not fit in its column is an error, also if the server is set up to cut it.
- `call` runs a procedure to its end at once. Its first rows are for the program, and those of its other queries are left out.
- A connection that can only read takes only statements that begin with `select`, `with`, `show` and the like, and the server refuses those that change something anyway.
- Rows come one by one, as from PostgreSQL. A statement waits up to 5 seconds for what another transaction locked, and then fails.

This was tested with versions 8.4 and 9. Servers of MariaDB are not tested.

## Good to know

- A connection belongs to the [thread](threads.md) that opened it. Open one in each thread that needs the database.
- SQLite checks foreign keys only after `bank.run("pragma foreign_keys = on")`.
- An error can have a part of the statement. The values are not in it, unless the database puts them there.
