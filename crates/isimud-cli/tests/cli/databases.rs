//! `std.db`, with the SQLite of the system and the servers that variables name.

use std::sync::{Mutex, PoisonError};

use super::*;

const SHOP: &str = r#"levelDefine: high
import std.db
import std.env
struct Product:
    id: int
    name: string
    price: decimal
bank = db.open("sqlite:shop.db")
bank.run("create table products (id integer primary key, name text not null, price numeric, stock int, weight real, photo blob)")
println(bank.run("insert into products values (?, ?, ?, ?, ?, ?)", [1, "Pen", decimal("2.50"), 10, 0.5, db.none()]))
println(bank.run("insert into products (name, price) values (?, ?), (?, ?)", ["O'Neil \"x\"; drop table products --", 7, "Çá ☃", decimal("19.90")]))
"#;

fn run_shop(test: &str, rest: &str) -> Output {
    let text = format!("{SHOP}{rest}");
    with_files(test, &[("t.imud", &text)], &["run", "t.imud"])
}

#[test]
fn databases_give_rows_as_structs() {
    let out = run_shop(
        "db_structs",
        r#"for p in bank.query[Product]("select id, name, price from products where price < ? order by id", [50]):
    println("{p.id} {p.name}: {p.price}")
println(bank.query[Product]("select * from products where id = ?", [3]).all())
println(bank.query[Product]("select * from products order by id").first().name)
println([p.id for p in bank.query[Product]("select * from products where id > 100")])
println(bank.run("update products set stock = ? where stock is null", [0]))
println(bank.run("delete from products where id = 99"), bank.run("create table other (x)"))
println(bank.query[Product]("select 7 as ID, 'a' as Name, 1.25 as PRICE").first())
"#,
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "1\n2\n1 Pen: 2.5\n2 O'Neil \"x\"; drop table products --: 7\n3 Çá ☃: 19.9\n\
         [Product(id: 3, name: \"Çá ☃\", price: 19.9)]\nPen\n[]\n2\n0 0\n\
         Product(id: 7, name: \"a\", price: 1.25)\n"
    );
}

#[test]
fn databases_give_rows_by_column() {
    let out = run_shop(
        "db_rows",
        r#"for row in bank.rows("select * from products order by id"):
    println(row.int("id"), row.string("name"), row.is_null("stock"), row.int("stock", -1), row.float("weight", 0), row.decimal("price", 0), row.bool("stock", true) if row.is_null("stock") else false)
rows = bank.rows("select 1 as a, 2.5 as b, 'x' as c, null as d, x'0102' as e, 1 as t")
println(rows.columns())
row = rows.first()
println(row.string("a"), row.string("b"), row.string("c"), row.string("d", "none"), row.bytes("e"), row.bool("t"), row.float("a"))
bank.run("update products set photo = ? where id = 1", [[u8(0), u8(255)]])
println(bank.rows("select photo from products where id = 1").first().bytes("photo"))
println(bank.rows("select ? as a, ? as b, ? as c, ? as d", [true, "", db.none(), 9007199254740993]).first().int("d"))
n = 0
for one in bank.rows("with recursive c(x) as (select 1 union all select x + 1 from c where x < 100000) select x from c"): n += one.int("x")
println(n)
"#,
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "1\n2\n1 Pen false 10 0.5 2.5 false\n2 O'Neil \"x\"; drop table products -- true -1 0.0 7 true\n\
         3 Çá ☃ true -1 0.0 19.9 true\n[\"a\", \"b\", \"c\", \"d\", \"e\", \"t\"]\n\
         1 2.5 x none [1, 2] true 1.0\n[0, 255]\n9007199254740993\n5000050000\n"
    );
}

#[test]
fn transactions_keep_all_or_nothing() {
    let out = run_shop(
        "db_transactions",
        r#"fn count(): return bank.rows("select count(*) as n from products").first().int("n")
bank.begin()
bank.run("delete from products")
println(count())
bank.rollback()
println(count())
bank.begin()
bank.run("delete from products where id = 1")
bank.commit()
println(count())
fn leave():
    other = db.open("sqlite:shop.db")
    other.begin()
    other.run("delete from products")
leave()
println(count())
other = db.open("sqlite:shop.db")
other.begin()
other.run("delete from products")
for row in other.rows("select 1 as x union select 2"):
    other.close()
    break
other.close()
println(count())
try: bank.commit()
except error: println(error)
try: other.run("select 1")
except error: println(error)
"#,
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "1\n2\n0\n3\n2\n2\n2\nSQLite: cannot commit - no transaction is active\nthe connection is closed\n"
    );
}

#[test]
fn databases_can_be_only_read() {
    let out = run_shop(
        "db_read_only",
        r#"reader = db.open("sqlite:shop.db", read_only: true)
println(reader.rows("select count(*) as n from products").first().int("n"))
for sql in ["delete from products", "create table x (y)", "with a as (select 1) insert into products (name) select 'x'", "pragma user_version = 3"]:
    try: reader.run(sql)
    except error: println(error)
try: db.open("sqlite:missing.db", read_only: true)
except error: println(error)
"#,
    );
    assert_eq!(stderr(&out), "");
    let denied = "SQLite: attempt to write a readonly database\n";
    assert_eq!(
        stdout(&out),
        format!(
            "1\n2\n3\n{}cannot open \"missing.db\": unable to open database file\n",
            denied.repeat(4)
        )
    );
}

#[test]
fn databases_tell_what_is_wrong() {
    let out = run_shop(
        "db_wrong",
        r#"fn attempt(sql: string, values: list[any] = []):
    try: println(bank.run(sql, values))
    except error: println(error)
attempt("selec 1")
attempt("select * from missing")
attempt("select 1; delete from products")
attempt("  -- nothing")
attempt("select ?", [])
attempt("select 1", [1, 2])
attempt("insert into products (id, name) values (1, 'again')")
attempt("select ?", [bank])
attempt("select ?", [decimal("1234567890.1234567")])
attempt("select 1 -- one\n ;  -- and no more")
fn read(sql: string, name: string):
    try: println(bank.rows(sql).first().int(name))
    except error: println(error)
read("select null as x", "x")
read("select 1 as x", "y")
read("select 1 as x, 2 as X", "x")
read("select 'a' as x", "x")
read("select 1.5 as x", "x")
read("select 1 as x where 1 = 2", "x")
try: println(bank.query[Product]("select 1 as id, 'a' as name").first())
except error: println(error)
try: println(bank.rows("select x'ff' as x").first().string("x"))
except error: println(error)
try: println(bank.rows("select cast(x'ff' as text) as x").first().string("x"))
except error: println(error)
rows = bank.rows("select id from products order by id")
old = rows.first()
rows.next()
try: println(old.int("id"))
except error: println(error)
try: println(bank.rows("select null as x").first().int("x", "a"))
except error: println(error)
for address in ["shop.db", "oracle:x", "sqlite:"]:
    try: db.open(address)
    except error: println(error)
try: db.open_from("ISIMUD_NO_SUCH_VARIABLE")
except error: println(error)
env.set("ISIMUD_TEST_DB", "sqlite:shop.db")
println(db.open_from("ISIMUD_TEST_DB", read_only: true).rows("select 5 as x").first().int("x"))
"#,
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        r#"1
2
SQLite: near "selec": syntax error
SQLite: no such table: missing
only one statement can run at a time
there is no statement to run
the statement has 1 `?`, but 0 values were given
the statement has 0 `?`, but 2 values were given
SQLite: UNIQUE constraint failed: products.id
value 1 has a type that databases do not have
SQLite cannot keep 1234567890.1234567 exactly; pass it as text
0
column `x` is NULL; give a value for that, as in `row.int("x", 0)`, or ask with `is_null`
there is no column `y`; there is `x`
there are two columns `x`; name one with `as`
column `x` has text, not an `int`
column `x` has 1.5, which is not whole
the query gave no rows
there is no column `price`; there are `id`, `name`
column `x` has bytes, not text
column `x` has text that is not UTF-8
this row is gone, as another one was read
the value for NULL is not an `int`
an address starts with the kind of database, as in `sqlite:shop.db`
there is no support for `oracle`; an address starts with `sqlite:`, `firebird:`, `postgres:` or `mysql:`
the address has no path, as in `sqlite:shop.db`
the variable `ISIMUD_NO_SUCH_VARIABLE` is not set
5
"#
    );
}

#[test]
fn databases_work_at_every_level() {
    let medium = r#"levelDefine: medium
import std.db
import std.string
struct User { name: string, age: int }
fn int count(bank: db.Connection) throws {
    return bank.rows("select count(*) as n from users").first().int("n")
}
fn main() throws {
    let bank = db.open("sqlite::memory:")
    bank.run("create table users (name text, age int)")
    bank.run("insert into users values (?, ?)", ["Ana", 30])
    for user in bank.query[User]("select * from users") { println(user) }
    println(count(bank))
}
"#;
    let low = r#"levelDefine: low
import std.db
import std.string
struct User { name: string, age: u8 }
fn main() throws {
    let bank: db.Connection = db.open("sqlite::memory:");
    bank.run("create table users (name text, age int)");
    bank.run("insert into users values (?, ?), (?, ?)", ["Ana", 30, "Bia", 7 as u8]);
    for user in bank.query::<User>("select * from users") { println(user); }
    for row in bank.rows("select age from users where age > ?", [10]) { println(row.int("age", 0)); }
    println(bank.rows("select ? as big", [18446744073709551615 as u64]).first().int("big"));
}
"#;
    let out = with_files("db_medium", &[("t.imud", medium)], &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "User(name: \"Ana\", age: 30)\n1\n");
    let out = with_files("db_low", &[("t.imud", low)], &["run", "t.imud"]);
    assert_eq!(
        stdout(&out),
        "User(name: \"Ana\", age: 30)\nUser(name: \"Bia\", age: 7)\n30\n"
    );
    assert!(
        stderr(&out).contains("18446744073709551615 is too large for a database"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_connection_stays_in_its_thread() {
    let text = "levelDefine: high
import std.db
bank = db.open(\"sqlite::memory:\")
fn work(): return bank.run(\"select 1\")
task = async work()
println(await task)
";
    let out = with_files("db_threads", &[("t.imud", text)], &["check", "t.imud"]);
    assert_ne!(out.status.code(), Some(0));
    let own = "levelDefine: high
import std.db
fn work(n: int) -> int:
    bank = db.open(\"sqlite::memory:\")
    bank.run(\"create table t (x)\")
    for i in 0..100: bank.run(\"insert into t values (?)\", [i * n])
    return bank.rows(\"select sum(x) as s from t\").first().int(\"s\")
tasks = [async work(n) for n in 0..8]
println([await task for task in tasks])
";
    let out = with_files("db_thread_each", &[("t.imud", own)], &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "[0, 4950, 9900, 14850, 19800, 24750, 29700, 34650]\n"
    );
}

/// The address of a server to test with, from a variable such as `ISIMUD_TEST_FIREBIRD`. Without it
/// there is nothing to test. The job `databases` of CI has all servers.
fn server(variable: &str) -> Option<String> {
    let address = std::env::var(variable).ok();
    if address.is_none() {
        eprintln!("skipped, as `{variable}` is not set");
    }
    address
}

/// Runs a program that opens the database in `ISIMUD_TEST_FIREBIRD` as `bank`.
///
/// One test at a time, as Firebird refuses to create two tables at once.
fn run_firebird(test: &str, body: &str) -> Option<Output> {
    static TURN: Mutex<()> = Mutex::new(());
    server("ISIMUD_TEST_FIREBIRD")?;
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let text = format!(
        "levelDefine: high\nimport std.db\nbank = db.open_from(\"ISIMUD_TEST_FIREBIRD\")\n{body}"
    );
    Some(with_files(test, &[("t.imud", &text)], &["run", "t.imud"]))
}

#[test]
fn firebird_reads_and_writes_every_type() {
    let Some(out) = run_firebird(
        "firebird_types",
        r#"bank.run("recreate table kinds (id int not null primary key, small smallint, big bigint, price numeric(9,2), wide decimal(18,4), f float, d double precision, c char(10), v varchar(50), flag boolean, on_day date, at_hour time, moment timestamp, notes blob sub_type text, photo blob, octets char(4) character set octets, latin varchar(20) character set win1252)")
sql = "insert into kinds (id, small, big, price, wide, f, d, c, v, flag, on_day, at_hour, moment, notes, photo, octets, latin) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
photo = [u8(n % 256) for n in 0..70000]
println(bank.run(sql, [1, -7, 9007199254740993, decimal("19.90"), decimal("-0.0500"), 0.1, 2.5, "Çá", "olá ☃", true, "2027-01-04", "10:20:30", "2027-01-04 10:20:30.1234", "text " * 9000, photo, [u8(1), u8(0), u8(255), u8(4)], "ação"]))
println(bank.run("insert into kinds (id, price, flag) values (?, ?, ?)", [2, db.none(), false]))
row = bank.rows("select * from kinds where id = ?", [1]).first()
println(row.int("small"), row.int("big"), row.decimal("price"), row.decimal("wide"))
println(row.float("f"), row.float("d"), row.float("price"), row.string("price"), row.decimal("d"))
println(row.string("c") + "|", row.string("v"), row.bool("flag"), row.string("flag"), row.string("latin"))
println(row.string("on_day"), row.string("at_hour"), row.string("moment"))
println(len(row.string("notes")), row.bytes("photo") == photo, row.bytes("octets"))
row = bank.rows("select * from kinds where id = 2").first()
println(row.is_null("price"), row.is_null("notes"), row.is_null("photo"), row.decimal("price", 0), row.bool("flag"))
println([r.int("id") for r in bank.rows("select id from kinds where price = ? or flag = ? order by id", [19.9, false])])
println([r.int("id") for r in bank.rows("select id from kinds where on_day between ? and ? and v like ?", ["2027-01-01", "2027-01-31", "ol%"])])
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "1\n1\n-7 9007199254740993 19.90 -0.0500\n\
         0.1 2.5 19.9 19.90 2.5\nÇá| olá ☃ true true ação\n\
         2027-01-04 10:20:30.0000 2027-01-04 10:20:30.1234\n\
         45000 true [1, 0, 255, 4]\n\
         true true true 0 false\n[1, 2]\n[1]\n"
    );
}

#[test]
fn firebird_has_wide_numbers_and_time_zones() {
    let Some(out) = run_firebird(
        "firebird_wide",
        r#"version = bank.rows("select rdb$get_context('SYSTEM', 'ENGINE_VERSION') as v from rdb$database").first().string("v")
fn show(kind: string, value: any):
    row = bank.rows("select cast(? as {kind}) as x from rdb$database", [value]).first()
    println(row.string("x"))
# Version 3 has none of these.
if version[0] != "3":
    show("numeric(38, 6)", decimal("12345678901234567890123456789012.123456"))
    show("numeric(38, 0)", decimal("-12345678901234567890123456789012345678"))
    show("decfloat(34)", decimal("1.250"))
    show("int128", 12345678901234567)
    show("timestamp with time zone", "2027-01-04 10:00:00 America/Sao_Paulo")
else: println("old")
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let text = stdout(&out);
    if text != "old\n" {
        assert_eq!(
            text,
            "12345678901234567890123456789012.123456\n-12345678901234567890123456789012345678\n\
             1.250\n12345678901234567\n2027-01-04 10:00:00.0000 America/Sao_Paulo\n"
        );
    }
}

#[test]
fn firebird_writes_dates_the_same_in_every_version() {
    let days = [
        "0001-01-01",
        "1600-02-29",
        "1858-11-16",
        "1858-11-17",
        "1900-02-28",
        "1900-03-01",
        "1999-12-31",
        "2000-02-29",
        "2000-03-01",
        "2027-01-31",
        "9999-12-31",
    ];
    let body = format!(
        r#"for day in {days:?}:
    row = bank.rows("select cast(? as date) as d, cast(? as timestamp) as t from rdb$database", [day, day + " 23:59:59.9999"]).first()
    println(row.string("d"), row.string("t"))
"#
    );
    let Some(out) = run_firebird("firebird_dates", &body) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let text = stdout(&out);
    assert_eq!(text.lines().count(), days.len());
    for (line, day) in text.lines().zip(days) {
        assert_eq!(line, format!("{day} {day} 23:59:59.9999"));
    }
}

#[test]
fn firebird_runs_transactions_and_structs() {
    let Some(out) = run_firebird(
        "firebird_transactions",
        r#"struct Item:
    id: int
    name: string
    price: decimal
bank.run("recreate table items (id int generated by default as identity primary key, name varchar(20) not null, price numeric(9,2))")
fn add(name: string, price: decimal) -> int:
    return bank.rows("insert into items (name, price) values (?, ?) returning id", [name, price]).first().int("id")
println(add("pen", 1.20), add("lamp", 35.90))
for item in bank.query[Item]("select id, name, price from items order by id"): println(item)
fn count(): return bank.rows("select count(*) as n from items").first().int("n")
bank.begin()
println(bank.run("delete from items"), count())
bank.rollback()
println(count())
bank.begin()
println(bank.run("update items set price = price * 2 where name = ?", ["pen"]))
bank.commit()
println(bank.query[Item]("select * from items order by id").first().price)
fn leave():
    other = db.open_from("ISIMUD_TEST_FIREBIRD")
    other.begin()
    other.run("delete from items")
leave()
println(count())
println(bank.run("update items set price = 1 where id = 99"), bank.rows("select * from items where id = 99").next())
n = 0
for row in bank.rows("execute block returns (x int) as begin x = 0; while (x < 20000) do begin x = x + 1; suspend; end end"): n += row.int("x")
println(n)
fn attempt(sql: string, values: list[any] = []):
    try: println(bank.run(sql, values))
    except error: println(error)
bank.begin()
attempt("insert into items (id, name) values (1, 'again')")
bank.run("insert into items (name) values ('kept')")
try: bank.begin()
except error: println(error)
rows = bank.rows("select id from items")
rows.next()
bank.commit()
try: rows.next()
except error: println(error)
println(count())
try: bank.commit()
except error: println(error)
attempt("commit")
attempt("selec 1")
attempt("select * from missing_table")
attempt("select id from items where id = ?")
attempt("insert into items (name) values (?)", [db.none()])
attempt("insert into items (name) values (?)", ["a name that is longer than twenty"])
attempt("")
for i in 0..300: bank.rows("select id from items").next()
bank.close()
attempt("select 1 from items")
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let text = stdout(&out);
    let start = "1 2\nItem(id: 1, name: \"pen\", price: 1.20)\nItem(id: 2, name: \"lamp\", price: 35.90)\n\
        2 0\n2\n1\n2.40\n2\n0 false\n200010000\n";
    assert!(text.starts_with(start), "{text}");
    let errors: Vec<_> = text[start.len()..].lines().collect();
    let wanted = [
        "Firebird: violation of PRIMARY or UNIQUE KEY constraint",
        "Firebird: there is a transaction already",
        "the transaction that these rows were part of is over",
        "3",
        "Firebird: there is no transaction to end",
        "use `commit()`",
        "Firebird: Token unknown",
        "Firebird: Table unknown, MISSING_TABLE",
        "the statement has 1 `?`, but 0 values were given",
        "Firebird: validation error for column",
        "Firebird: arithmetic exception, numeric overflow, or string truncation",
        "there is no statement to run",
        "the connection is closed",
    ];
    assert_eq!(errors.len(), wanted.len(), "{text}");
    for (error, wanted) in errors.iter().zip(wanted) {
        assert!(error.contains(wanted), "{error}\nwanted: {wanted}");
    }
}

#[test]
fn firebird_can_be_only_read() {
    let Some(out) = run_firebird(
        "firebird_read_only",
        r#"bank.run("recreate table looked_at (x int)")
bank.run("recreate sequence numbers")
bank.run("insert into looked_at values (5)")
reader = db.open_from("ISIMUD_TEST_FIREBIRD", read_only: true)
println(reader.rows("select x from looked_at").first().int("x"))
for sql in ["delete from looked_at", "insert into looked_at values (1)", "create table looked_too (x int)", "execute block as begin insert into looked_at values (2); end", "execute block as begin in autonomous transaction do insert into looked_at values (3); end"]:
    try: println("changed", reader.run(sql))
    except error: println("refused")
reader.begin()
try: println("changed", reader.run("delete from looked_at"))
except error: println(error)
reader.rollback()
println(bank.rows("select count(*) as n from looked_at").first().int("n"))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "5\nrefused\nrefused\nrefused\nrefused\nrefused\n\
         Firebird: attempted update during read-only transaction\n1\n"
    );
}

#[test]
fn addresses_of_servers_are_checked() {
    let text = r#"levelDefine: high
import std.db
for address in ["firebird://", "firebird://host", "firebird://host/", "firebird:shop.fdb", "firebird://ana:secret@host:x/shop", "firebird://ana:sec%zzret@host/shop", "firebird://ana:secret@127.0.0.1:1/shop"]:
    try: db.open(address)
    except error: println(error)
"#;
    let dir = workdir("server_addresses");
    fs::write(dir.join("t.imud"), text).unwrap();
    let run = |library: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
        command.current_dir(&dir).args(["run", "t.imud"]);
        if let Some(library) = library {
            command.env("ISIMUD_FIREBIRD_LIBRARY", library);
        }
        command.output().unwrap()
    };
    let out = run(Some("nowhere/libfbclient.so"));
    let text = stdout(&out);
    let start = format!(
        "{}`x` is not a port\n`%` in an address needs two digits after it, as in `%40` for `@`\n\
         cannot load the client library of Firebird from \"nowhere/libfbclient.so\", \
         which `ISIMUD_FIREBIRD_LIBRARY` names",
        "write the address as in `firebird://user:password@host/database`\n".repeat(4)
    );
    assert!(text.starts_with(&start), "{text}{}", stderr(&out));
    if server("ISIMUD_TEST_FIREBIRD").is_some() {
        let out = stdout(&run(None));
        let last = out.lines().last().unwrap();
        assert!(
            last.starts_with("cannot open \"127.0.0.1/1:shop\": "),
            "{last}"
        );
        assert!(!last.contains("secret"), "{last}");
    }
}

/// The report of a stock, as in `examples`, is the same in every database.
#[test]
fn the_stock_report_example_works() {
    let dir = workdir("stock_report");
    let program = repo_root().join("examples/high/stock_report.imud");
    let run = |address: &str, file: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
            .current_dir(&dir)
            .env("STOCK_DB", address)
            .arg("run")
            .arg(&program)
            .args(["2027-01-01", "2027-01-31", file])
            .output()
            .unwrap();
        assert_eq!(stderr(&out), "");
        assert!(
            stdout(&out).contains("All of it is worth 819.77\n"),
            "{}",
            stdout(&out)
        );
        fs::read_to_string(dir.join(file)).unwrap()
    };
    let made = run("", "first.csv");
    assert_eq!(
        made,
        "product,before,in,out,after,worth\r\n\
         \"Coffee, ground\",10,5,2.25,12.75,495.98\r\n\
         Rice,50.5,0,0.3,50.2,323.79\r\n"
    );
    assert_eq!(run("", "again.csv"), made);
    if let Some(address) = server("ISIMUD_TEST_POSTGRES") {
        assert_eq!(
            run(&address, "postgres.csv"),
            "product,before,in,out,after,worth\r\n\
             \"Coffee, ground\",10.000,5.000,2.250,12.750,495.98\r\n\
             Rice,50.500,0,0.300,50.200,323.79\r\n"
        );
    }
    if let Some(address) = server("ISIMUD_TEST_MYSQL") {
        assert_eq!(
            run(&address, "mysql.csv"),
            "product,before,in,out,after,worth\r\n\
             \"Coffee, ground\",10.000,5.000,2.250,12.750,495.98\r\n\
             Rice,50.500,0,0.300,50.200,323.79\r\n"
        );
    }
    if let Some(address) = server("ISIMUD_TEST_FIREBIRD") {
        assert_eq!(
            run(&address, "firebird.csv"),
            "product,before,in,out,after,worth\r\n\
             \"Coffee, ground\",10.000,5.000,2.250,12.750,495.98\r\n\
             Rice,50.500,0,0.300,50.200,323.79\r\n"
        );
    }
}

/// Not only once the rows are let go, where a failure could not be told.
#[test]
fn firebird_keeps_what_a_statement_with_rows_changed() {
    let Some(out) = run_firebird(
        "firebird_returning",
        r#"bank.run("recreate table kept (id int, notes blob sub_type text)")
other = db.open_from("ISIMUD_TEST_FIREBIRD")
fn count(): return other.rows("select count(*) as n from kept").first().int("n")
one = bank.rows("insert into kept values (1, 'a') returning id")
println(one.next(), one.item().int("id"), count())
with_notes = bank.rows("insert into kept values (2, 'long') returning notes")
println(with_notes.next(), with_notes.item().string("notes"), with_notes.next(), count())
bank.begin()
println(one.next())
bank.rollback()
all = bank.rows("select id from kept order by id")
while all.next(): println(all.item().int("id"))
println(all.next())
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "true 1 1\ntrue long false 2\nfalse\n1\n2\nfalse\n"
    );
}

/// Runs a program that opens the database in `ISIMUD_TEST_POSTGRES` as `bank`. The tests take turns
/// there too.
fn run_postgres(test: &str, body: &str) -> Option<Output> {
    static TURN: Mutex<()> = Mutex::new(());
    server("ISIMUD_TEST_POSTGRES")?;
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let text = format!(
        "levelDefine: high\nimport std.db\nbank = db.open_from(\"ISIMUD_TEST_POSTGRES\")\n{body}"
    );
    Some(with_files(test, &[("t.imud", &text)], &["run", "t.imud"]))
}

#[test]
fn postgres_reads_and_writes_every_type() {
    let Some(out) = run_postgres(
        "postgres_types",
        r#"bank.run("drop table if exists kinds")
bank.run("create table kinds (id int primary key, small smallint, big bigint, price numeric(9,2), huge numeric(38,6), free numeric, f real, d double precision, c char(10), v varchar(50), t text, flag boolean, on_day date, at_hour time, moment timestamp, zoned timestamptz, photo bytea, code uuid, data jsonb, tags text[])")
sql = "insert into kinds values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
photo = [u8(n % 256) for n in 0..70000]
bank.run("set timezone = 'UTC'")
println(bank.run(sql, [1, -7, 9007199254740993, decimal("19.90"), decimal("12345678901234567890123456789012.123456"), 0.1, 0.1, 2.5, "Çá", "olá ☃", "text " * 9000, true, "2027-01-04", "10:20:30", "2027-01-04 10:20:30.1234", "2027-01-04 10:00:00-03", photo, "a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11", "\{\"a\": [1, 2]}", "\{x,y}"]))
println(bank.run("insert into kinds (id, price, flag, photo) values (?, ?, ?, ?)", [2, db.none(), 0, "a\\b"]))
row = bank.rows("select * from kinds where id = ?", [1]).first()
println(row.int("small"), row.int("big"), row.decimal("price"), row.decimal("huge"), row.decimal("free"))
println(row.float("f"), row.float("d"), row.float("price"), row.string("price"), row.decimal("d"))
println(row.string("c") + "|", row.string("v"), len(row.string("t")), row.bool("flag"), row.string("flag"))
println(row.string("on_day"), row.string("at_hour"), row.string("moment"), row.string("zoned"))
println(row.bytes("photo") == photo, row.string("code"), row.string("data"), row.string("tags"))
row = bank.rows("select * from kinds where id = 2").first()
println(row.is_null("price"), row.is_null("t"), row.decimal("price", 0), row.bool("flag"), row.bytes("photo"))
println([r.int("id") for r in bank.rows("select id from kinds where price = ? or flag = ? order by id", [19.9, false])])
println([r.int("id") for r in bank.rows("select id from kinds where on_day between ? and ? and v like ?", ["2027-01-01", "2027-01-31", "ol%"])])
println(bank.rows("select sum(big) as n from kinds").first().int("n"), bank.rows("select cast(? as boolean) as b", [true]).first().bool("b"))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "1\n1\n-7 9007199254740993 19.90 12345678901234567890123456789012.123456 0.1\n\
         0.1 2.5 19.9 19.90 2.5\nÇá| olá ☃ 45000 true true\n\
         2027-01-04 10:20:30 2027-01-04 10:20:30.1234 2027-01-04 13:00:00+00\n\
         true a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11 {\"a\": [1, 2]} {x,y}\n\
         true true 0 false [97, 92, 98]\n[1, 2]\n[1]\n9007199254740993 true\n"
    );
}

#[test]
fn postgres_finds_the_places_of_values() {
    let Some(out) = run_postgres(
        "postgres_places",
        r#"fn show(sql: string, values: list[any]):
    try: println(bank.rows(sql, values).first().string("x"))
    except error: println(error)
show("select '?' || \"?\" || ? as x from (select 'q' as \"?\") t -- ?", ["a"])
show("select /* ? /* ? */ ? */ E'\\'?' || $$?$$ || $a$ $$ ? $a$ || ? as x", ["b"])
show("select '\{\"k\": 1}'::jsonb ?? ? as x", ["k"])
show("select 'it''s?' || cast(? as text) || a$b as x from (select 1 as a$b) t", ["c"])
show("select $1 as x", ["d"])
show("select ? as x", ["a\0b"])
show("select cast(? as int) as x", ["seven"])
show("select cast(? as int) as x", [[u8(1)]])
show("select cast(? as int) as x", [])
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "?qa\n'?? $$ ? b\ntrue\nit's?c1\n\
         a value is written `?`, not `$1`\n\
         PostgreSQL does not take text with a zero byte\n\
         PostgreSQL: invalid input syntax for type integer: \"seven\"\n\
         PostgreSQL takes bytes only for a `bytea`\n\
         the statement has 1 `?`, but 0 values were given\n"
    );
}

#[test]
fn postgres_runs_transactions_and_structs() {
    let Some(out) = run_postgres(
        "postgres_transactions",
        r#"struct Item:
    id: int
    name: string
    price: decimal
bank.run("drop table if exists items")
bank.run("create table items (id int generated by default as identity primary key, name varchar(20) not null, price numeric(9,2))")
other = db.open_from("ISIMUD_TEST_POSTGRES")
fn count(of: db.Connection): return of.rows("select count(*) as n from items").first().int("n")
added = bank.rows("insert into items (name, price) values (?, ?), ('lamp', 35.90) returning id", ["pen", 1.20])
println(added.next(), added.item().int("id"), count(other), added.next(), added.item().int("id"), added.next())
for item in bank.query[Item]("select id, name, price from items order by id"): println(item)
bank.begin()
println(bank.run("delete from items"), count(bank), count(other))
bank.rollback()
bank.begin()
println(bank.run("update items set price = price * 2 where name = ?", ["pen"]))
bank.commit()
println(bank.query[Item]("select * from items order by id").first().price)
fn leave():
    left = db.open_from("ISIMUD_TEST_POSTGRES")
    left.begin()
    left.run("delete from items")
leave()
println(count(bank), bank.run("update items set price = 1 where id = 99"), bank.run("select * from items"))
# Two results that are read at the same time, and changes in between.
total = 0
for a in bank.rows("select n from generate_series(1, 300) as n"):
    for b in bank.rows("select n from generate_series(1, 3) as n where n <= ?", [a.int("n")]): total += b.int("n")
    if a.int("n") % 100 == 0: bank.run("insert into items (name) values (?)", ["loop"])
println(total, count(bank))
first = bank.rows("select n from generate_series(1, 100000) as n").first().int("n")
println(first, bank.run("delete from items where name = 'loop'"))
kept = bank.rows("select n, 10 / (n - 3) as d from generate_series(1, 5) as n")
println(kept.next(), kept.item().int("n"), count(bank))
try:
    while kept.next(): println(kept.item().int("n"))
except error: println(error)
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "true 1 2 true 2 false\nItem(id: 1, name: \"pen\", price: 1.20)\n\
         Item(id: 2, name: \"lamp\", price: 35.90)\n2 0 2\n1\n2.40\n2 0 0\n1792 5\n1 3\ntrue 1 2\n2\n\
         PostgreSQL: division by zero\n"
    );
}

#[test]
fn postgres_tells_what_is_wrong() {
    let Some(out) = run_postgres(
        "postgres_errors",
        r#"bank.run("drop table if exists wrongs")
bank.run("create table wrongs (id int primary key, name varchar(5) not null)")
bank.run("insert into wrongs values (1, 'a')")
fn attempt(sql: string, values: list[any] = []):
    try: println(bank.run(sql, values))
    except error: println(error)
attempt("insert into wrongs values (1, 'again')")
attempt("insert into wrongs values (2, ?)", [db.none()])
attempt("selec 1")
attempt("select * from missing_table")
attempt("select 1; select 2")
attempt(" -- nothing\n ;")
attempt("commit")
attempt("/* a */ Begin")
attempt("rollback")
attempt("copy wrongs from stdin")
attempt("copy wrongs to stdout")
try: bank.commit()
except error: println(error)
bank.begin()
try: bank.begin()
except error: println(error)
attempt("insert into wrongs values (3, 'c')")
attempt("insert into wrongs values (1, 'b')")
attempt("select 1")
try: bank.commit()
except error: println(error)
println(bank.rows("select count(*) as n from wrongs").first().int("n"))
bank.begin()
bank.run("savepoint here")
attempt("insert into wrongs values (1, 'b')")
bank.run("rollback to here")
bank.run("insert into wrongs values (4, 'd')")
bank.commit()
println(bank.rows("select count(*) as n from wrongs").first().int("n"))
bank.run("alter table wrongs add extra int")
println(bank.rows("select * from wrongs").columns())
bank.close()
attempt("select 1")
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "PostgreSQL: duplicate key value violates unique constraint \"wrongs_pkey\"\n\
         PostgreSQL: null value in column \"name\" of relation \"wrongs\" violates not-null constraint\n\
         PostgreSQL: syntax error at or near \"selec\"\n\
         PostgreSQL: relation \"missing_table\" does not exist\n\
         PostgreSQL: cannot insert multiple commands into a prepared statement\n\
         there is no statement to run\n\
         to end a transaction, use `commit()`\n\
         for a transaction, use `begin()`\n\
         to end a transaction, use `rollback()`\n\
         there is no support for `copy` between PostgreSQL and the program\n\
         there is no support for `copy` between PostgreSQL and the program\n\
         PostgreSQL: there is no transaction to end\n\
         PostgreSQL: there is a transaction already\n1\n\
         PostgreSQL: duplicate key value violates unique constraint \"wrongs_pkey\"\n\
         PostgreSQL: current transaction is aborted, commands ignored until end of transaction block\n\
         PostgreSQL: nothing was kept, as a statement of the transaction failed\n1\n\
         PostgreSQL: duplicate key value violates unique constraint \"wrongs_pkey\"\n2\n\
         [\"id\", \"name\", \"extra\"]\nthe connection is closed\n"
    );
}

#[test]
fn postgres_can_be_only_read() {
    let Some(out) = run_postgres(
        "postgres_read_only",
        r#"bank.run("drop table if exists looked_at")
bank.run("create table looked_at (x int)")
bank.run("insert into looked_at values (5)")
reader = db.open_from("ISIMUD_TEST_POSTGRES", read_only: true)
println(reader.rows("select x from looked_at").first().int("x"))
fn attempt(sql: string):
    try: println("done", reader.run(sql))
    except error: println(error)
changes = ["delete from looked_at", "create table looked_too (x int)", "do $$ begin insert into looked_at values (2); end $$", "do $$ begin commit; insert into looked_at values (2); end $$", "with a as (insert into looked_at values (3) returning x) select * from a"]
for sql in changes: attempt(sql)
attempt("set transaction read write")
attempt("set transaction_read_only = off")
attempt("set default_transaction_read_only = off")
attempt("set session characteristics as transaction read write")
attempt("delete from looked_at")
reader.begin()
attempt("set transaction read write")
reader.rollback()
reader.begin()
attempt("delete from looked_at")
reader.rollback()
total = 0
for a in reader.rows("select n from generate_series(1, 3) as n"):
    for b in reader.rows("select x from looked_at"): total += a.int("n") * b.int("x")
println(total, bank.rows("select count(*) as n from looked_at").first().int("n"))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let refused =
        |what: &str| format!("PostgreSQL: cannot execute {what} in a read-only transaction\n");
    let late = "PostgreSQL: transaction read-write mode must be set before any query\n";
    assert_eq!(
        stdout(&out),
        [
            "5\n",
            &refused("DELETE"),
            &refused("CREATE TABLE"),
            &refused("INSERT"),
            "PostgreSQL: invalid transaction termination\n",
            &refused("SELECT"),
            late,
            late,
            "done 0\ndone 0\n",
            &refused("DELETE"),
            late,
            &refused("DELETE"),
            "30 1\n",
        ]
        .concat()
    );
}

#[test]
fn addresses_of_postgres_are_checked() {
    let text = r#"levelDefine: high
import std.db
for address in ["postgres://host", "postgresql://host:0/shop", "postgres://ana:secret@host/shop?color=red", "postgres://ana:secret@127.0.0.1:1/shop?sslmode=disable"]:
    try: db.open(address)
    except error: println(error)
"#;
    let dir = workdir("postgres_addresses");
    fs::write(dir.join("t.imud"), text).unwrap();
    let run = |library: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
        command.current_dir(&dir).args(["run", "t.imud"]);
        if let Some(library) = library {
            command.env("ISIMUD_POSTGRES_LIBRARY", library);
        }
        command.output().unwrap()
    };
    let out = run(Some("nowhere/libpq.so"));
    let text = stdout(&out);
    let start = "write the address as in `postgres://user:password@host/database`\n`0` is not a port\n\
                 there is no support for `color` in an address of PostgreSQL\n\
                 cannot load the client library of PostgreSQL from \"nowhere/libpq.so\", \
                 which `ISIMUD_POSTGRES_LIBRARY` names";
    assert!(text.starts_with(start), "{text}{}", stderr(&out));
    if let Some(address) = server("ISIMUD_TEST_POSTGRES") {
        let out = stdout(&run(None));
        let last = out.lines().last().unwrap();
        assert!(
            last.starts_with(
                "cannot open \"shop\": connection to server at \"127.0.0.1\", port 1 failed"
            ),
            "{last}"
        );
        assert!(!last.contains("secret"), "{last}");
        let text = format!(
            "levelDefine: high\nimport std.db\ntry: db.open(\"{address}?sslmode=require\")\nexcept error: println(error)\n"
        );
        fs::write(dir.join("t.imud"), text).unwrap();
        let out = stdout(&run(None));
        assert!(
            out.contains("server does not support SSL, but SSL was required"),
            "{out}"
        );
    }
}

/// Runs a program that opens the database in `ISIMUD_TEST_MYSQL` as `bank`. The tests take turns
/// there too.
fn run_mysql(test: &str, body: &str) -> Option<Output> {
    static TURN: Mutex<()> = Mutex::new(());
    server("ISIMUD_TEST_MYSQL")?;
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let text = format!(
        "levelDefine: high\nimport std.db\nimport std.time\nbank = db.open_from(\"ISIMUD_TEST_MYSQL\")\n{body}"
    );
    Some(with_files(test, &[("t.imud", &text)], &["run", "t.imud"]))
}

#[test]
fn mysql_reads_and_writes_every_type() {
    let Some(out) = run_mysql(
        "mysql_types",
        r#"bank.run("drop table if exists kinds")
bank.run("create table kinds (id int primary key, tiny tinyint, big bigint, huge bigint unsigned, price decimal(9,2), exact decimal(38,6), f float, d double, c char(10), v varchar(50), t longtext, flag boolean, bits bit(10), y year, on_day date, at_hour time(2), moment datetime(4), zoned timestamp null, photo longblob, code binary(3), data json, choice enum('a','b'), many set('x','y'))")
sql = "insert into kinds values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
photo = [u8(n % 256) for n in 0..70000]
bank.run("set time_zone = '+00:00'")
println(bank.run(sql, [1, -7, 9007199254740993, decimal("18446744073709551615"), decimal("19.90"), decimal("12345678901234567890123456789012.123456"), 0.1, 0.1, "Çá", "olá ☃", "text " * 9000, true, 515, 2027, "2027-01-04", "-100:20:30.5", "2027-01-04 10:20:30.1234", "2027-01-04 10:00:00", photo, [u8(0), u8(255), u8(1)], "\{\"a\": [1, 2]}", "b", "x,y"]))
println(bank.run("insert into kinds (id, price, flag, photo, v) values (?, ?, ?, ?, ?)", [2, db.none(), 0, "a\\b", ""]))
row = bank.rows("select * from kinds where id = ?", [1]).first()
println(row.int("tiny"), row.int("big"), row.string("huge"), row.decimal("huge"), row.decimal("price"), row.decimal("exact"))
try: row.int("huge")
except error: println(error)
println(row.float("f"), row.float("d"), row.float("price"), row.string("price"), row.decimal("d"), row.string("f"))
println(row.string("c") + "|", row.string("v"), len(row.string("t")), row.bool("flag"), row.int("bits"), row.int("y"))
println(row.string("on_day"), row.string("at_hour"), row.string("moment"), row.string("zoned"))
println(row.bytes("photo") == photo, row.bytes("code"), row.string("data"), row.string("choice"), row.string("many"))
row = bank.rows("select * from kinds where id = 2").first()
println(row.is_null("price"), row.is_null("t"), row.decimal("price", 0), row.bool("flag"), row.bytes("photo"), row.string("v") + "|")
println([r.int("id") for r in bank.rows("select id from kinds where price = ? or flag = ? order by id", [19.9, false])])
println([r.int("id") for r in bank.rows("select id from kinds where on_day between ? and ? and v like ?", ["2027-01-01", "2027-01-31", "ol%"])])
println(bank.rows("select sum(big) as n from kinds").first().int("n"), bank.rows("select count(*) > 1 as b from kinds").first().bool("b"))
# Rows whose texts get longer and shorter.
sizes = bank.rows("select repeat('é', n) as w, n from (select 3 as n union all select 5000 union all select 0 union all select 700000 union all select 1) t")
while sizes.next(): println(len(sizes.item().string("w")))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "1\n1\n-7 9007199254740993 18446744073709551615 18446744073709551615 19.90 12345678901234567890123456789012.123456\n\
         column `huge` has 18446744073709551615, which does not fit in an `int`\n\
         0.1 0.1 19.9 19.90 0.1 0.1\nÇá| olá ☃ 45000 true 515 2027\n\
         2027-01-04 -100:20:30.50 2027-01-04 10:20:30.1234 2027-01-04 10:00:00\n\
         true [0, 255, 1] {\"a\": [1, 2]} b x,y\n\
         true true 0 false [97, 92, 98] |\n[1, 2]\n[1]\n9007199254740993 true\n\
         3\n5000\n0\n700000\n1\n"
    );
}

#[test]
fn mysql_finds_the_places_of_values() {
    let Some(out) = run_mysql(
        "mysql_places",
        r#"fn show(sql: string, values: list[any]):
    try: println(bank.rows(sql, values).first().string("x"))
    except error: println(error)
show("select concat('?', \"?\", 'a\\'?', ?) as x from (select 1 as `?`) t -- ?", ["a"])
show("select /* ? */ concat('it''s?', ?) as x # ?", ["b"])
show("select ? as x", ["a\0b' or 1 = 1 -- "])
show("select cast(? as signed) + ? as x", ["7", 1])
show("select ? as x", [])
show("", [])
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "??a'?a\nit's?b\na\0b' or 1 = 1 -- \n8\n\
         the statement has 1 `?`, but 0 values were given\nthere is no statement to run\n"
    );
}

#[test]
fn mysql_runs_transactions_and_structs() {
    let Some(out) = run_mysql(
        "mysql_transactions",
        r#"struct Item:
    id: int
    name: string
    price: decimal
bank.run("drop table if exists items")
bank.run("create table items (id int auto_increment primary key, name varchar(20) not null, price decimal(9,2))")
other = db.open_from("ISIMUD_TEST_MYSQL")
fn count(of: db.Connection): return of.rows("select count(*) as n from items").first().int("n")
println(bank.run("insert into items (name, price) values (?, ?), ('lamp', 35.90)", ["pen", 1.20]), bank.rows("select last_insert_id() as n").first().int("n"))
for item in bank.query[Item]("select id, name, price from items order by id"): println(item)
bank.begin()
println(bank.run("delete from items"), count(bank), count(other))
bank.rollback()
bank.begin()
println(bank.run("update items set price = price * 2 where name = ?", ["pen"]))
bank.commit()
println(bank.query[Item]("select * from items order by id").first().price)
fn leave():
    left = db.open_from("ISIMUD_TEST_MYSQL")
    left.begin()
    left.run("delete from items")
leave()
# Rows that already are as asked count too, as in the other databases.
println(count(bank), bank.run("update items set price = 1 where id = 99"), bank.run("update items set name = name"), bank.run("select * from items"))
# Two results that are read at the same time, and changes in between.
bank.run("set session cte_max_recursion_depth = 200000")
series = "with recursive s(n) as (select 1 union all select n + 1 from s where n < ?) "
total = 0
for a in bank.rows(series + "select n from s", [300]):
    for b in bank.rows(series + "select n from s where n <= ?", [3, a.int("n")]): total += b.int("n")
    if a.int("n") % 100 == 0: bank.run("insert into items (name) values (?)", ["loop"])
println(total, count(bank))
first = bank.rows(series + "select n from s", [100000]).first().int("n")
println(first, bank.run("delete from items where name = 'loop'"))
kept = bank.rows(series + "select n, if(n = 4, (select 1 union select 2), n) as d from s", [5])
println(kept.next(), kept.item().int("n"), count(bank))
try:
    while kept.next(): println(kept.item().int("n"))
except error: println(error)
# The same statement with other columns.
again = "select * from items where id = 1"
println(bank.rows(again).first().string("name"))
bank.run("alter table items add extra int, drop price")
println(bank.rows(again).columns(), bank.rows(again).first().is_null("extra"))
other.run("alter table items add more int")
println(bank.rows(again).first().is_null("more"))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "2 1\nItem(id: 1, name: \"pen\", price: 1.20)\n\
         Item(id: 2, name: \"lamp\", price: 35.90)\n2 0 2\n1\n2.40\n2 0 2 0\n1792 5\n1 3\ntrue 1 2\n2\n3\n\
         MySQL: Subquery returns more than 1 row\npen\n\
         [\"id\", \"name\", \"extra\"] true\ntrue\n"
    );
}

#[test]
fn mysql_tells_what_is_wrong() {
    let Some(out) = run_mysql(
        "mysql_errors",
        r#"bank.run("drop table if exists wrongs")
bank.run("create table wrongs (id int primary key, name varchar(5) not null)")
bank.run("insert into wrongs values (1, 'a')")
fn attempt(sql: string, values: list[any] = []):
    try: println(bank.run(sql, values))
    except error: println(error)
fn count(): return bank.rows("select count(*) as n from wrongs").first().int("n")
attempt("insert into wrongs values (1, 'again')")
attempt("insert into wrongs values (2, ?)", [db.none()])
attempt("insert into wrongs values (2, 'too long')")
attempt("select * from missing_table")
attempt("select 1; drop table wrongs")
attempt(" # nothing\n -- more\n ;")
attempt("commit")
attempt("/* a */ Begin")
attempt("/*!50000 commit */")
attempt("start  /* b */ transaction")
attempt("rollback")
attempt("set @a = 1, autocommit = 0")
attempt("xa start 'a'")
try: bank.commit()
except error: println(error)
bank.begin()
try: bank.begin()
except error: println(error)
attempt("insert into wrongs values (3, 'c')")
attempt("insert into wrongs values (1, 'b')")
attempt("create table wrongs_too (id int)")
attempt("truncate table wrongs")
attempt("create temporary table for_now (id int)")
bank.rollback()
println(count())
bank.begin()
bank.run("savepoint here")
bank.run("insert into wrongs values (3, 'c')")
bank.run("rollback to here")
bank.run("insert into wrongs values (4, 'd')")
bank.commit()
println(count())
# These cannot be prepared by the server.
bank.run("drop procedure if exists twice")
bank.run("create procedure twice(in x int) begin select x * 2 as y; select 'left out' as z; insert into wrongs values (x, 'p'); end")
twice = bank.rows("call twice(?)", [5])
println(twice.next(), twice.item().int("y"), twice.next(), count())
attempt("call twice(?)", [5])
println(count())
bank.close()
attempt("select 1")
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let ends =
        |what: &str| format!("MySQL ends a transaction at `{what}`, so it cannot be part of one\n");
    assert_eq!(
        stdout(&out),
        [
            "MySQL: Duplicate entry '1' for key 'wrongs.PRIMARY'\n\
             MySQL: Column 'name' cannot be null\n\
             MySQL: Data too long for column 'name' at row 1\n\
             MySQL: Table 'shop.missing_table' doesn't exist\n\
             MySQL: You have an error in your SQL syntax; check the manual that corresponds to your \
             MySQL server version for the right syntax to use near 'drop table wrongs' at line 1\n\
             there is no statement to run\n\
             to end a transaction, use `commit()`\n\
             for a transaction, use `begin()`\n\
             to end a transaction, use `commit()`\n\
             for a transaction, use `begin()`\n\
             to end a transaction, use `rollback()`\n\
             for a transaction, use `begin()`\n\
             for a transaction, use `begin()`\n\
             MySQL: there is no transaction to end\n\
             MySQL: there is a transaction already\n1\n\
             MySQL: Duplicate entry '1' for key 'wrongs.PRIMARY'\n",
            &ends("create"),
            &ends("truncate"),
            "0\n1\n2\ntrue 10 false 3\n\
             MySQL: Duplicate entry '5' for key 'wrongs.PRIMARY'\n3\nthe connection is closed\n",
        ]
        .concat()
    );
}

/// The server undoes the whole transaction then. What comes after must not be kept without it.
#[test]
fn mysql_keeps_nothing_after_a_deadlock() {
    let Some(out) = run_mysql(
        "mysql_deadlock",
        r#"bank.run("drop table if exists locks")
bank.run("create table locks (id int primary key, n int)")
bank.run("insert into locks values (1, 0), (2, 0), (3, 0)")
fn other():
    mine = db.open_from("ISIMUD_TEST_MYSQL")
    mine.begin()
    # The server gives up the transaction that changed less.
    mine.run("update locks set n = 5 where id in (2, 3)")
    time.sleep(0.5)
    mine.run("update locks set n = 6 where id = 1")
    mine.commit()
bank.begin()
bank.run("update locks set n = 1 where id = 1")
task = async other()
time.sleep(0.2)
try: bank.run("update locks set n = 1 where id = 2")
except error: println(error)
try: bank.run("insert into locks values (9, 9)")
except error: println(error)
try: bank.commit()
except error: println(error)
await task
println([r.int("n") for r in bank.rows("select n from locks order by id")])
bank.begin()
bank.run("insert into locks values (4, 4)")
bank.commit()
println(bank.rows("select count(*) as n from locks").first().int("n"))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let lost = "MySQL: the server has undone this transaction; use `rollback()` and start again\n";
    assert_eq!(
        stdout(&out),
        [
            "MySQL: Deadlock found when trying to get lock; try restarting transaction\n",
            lost,
            "MySQL: nothing was kept, as the server has undone the transaction\n[6, 5, 5]\n4\n",
        ]
        .concat()
    );
}

#[test]
fn mysql_can_be_only_read() {
    let Some(out) = run_mysql(
        "mysql_read_only",
        r#"bank.run("drop table if exists looked_at")
bank.run("create table looked_at (x int)")
bank.run("insert into looked_at values (5)")
bank.run("drop procedure if exists sneak")
bank.run("create procedure sneak() begin commit; insert into looked_at values (2); end")
reader = db.open_from("ISIMUD_TEST_MYSQL", read_only: true)
println(reader.rows("select x from looked_at").first().int("x"))
fn attempt(sql: string):
    try: println("done", reader.run(sql))
    except error: println(error)
changes = ["delete from looked_at", "create table looked_too (x int)", "call sneak()", "set session transaction read write", "/*! drop */ table looked_at"]
for sql in changes: attempt(sql)
attempt("with a as (select 1 as x) delete from looked_at where x in (select x from a)")
attempt("(select 1)")
attempt("explain select * from looked_at")
attempt("show tables")
reader.begin()
attempt("delete from looked_at")
attempt("with a as (select 1 as x) delete from looked_at where x in (select x from a)")
println(reader.rows("select x from looked_at").first().int("x"))
reader.rollback()
total = 0
for a in reader.rows("select 1 as n union all select 2 union all select 3"):
    for b in reader.rows("select x from looked_at"): total += a.int("n") * b.int("x")
println(total, bank.rows("select count(*) as n from looked_at").first().int("n"))
"#,
    ) else {
        return;
    };
    assert_eq!(stderr(&out), "");
    let only = |what: &str| format!("the connection can only read, and `{what}` does more\n");
    let refused = "MySQL: Cannot execute statement in a READ ONLY transaction.\n";
    assert_eq!(
        stdout(&out),
        [
            "5\n",
            &only("delete"),
            &only("create"),
            &only("call"),
            &only("set"),
            &only("drop"),
            refused,
            "done 0\ndone 0\ndone 0\n",
            &only("delete"),
            refused,
            "5\n30 1\n",
        ]
        .concat()
    );
}

#[test]
fn addresses_of_mysql_are_checked() {
    let text = r#"levelDefine: high
import std.db
for address in ["mysql://host", "mysql://host:0/shop", "mysql://ana:secret@host/shop?color=red", "mysql://ana:secret@host/shop?ssl-mode=maybe", "mysql://ana:secret@127.0.0.1:1/shop"]:
    try: db.open(address)
    except error: println(error)
"#;
    let dir = workdir("mysql_addresses");
    fs::write(dir.join("t.imud"), text).unwrap();
    let run = |library: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
        command.current_dir(&dir).args(["run", "t.imud"]);
        if let Some(library) = library {
            command.env("ISIMUD_MYSQL_LIBRARY", library);
        }
        command.output().unwrap()
    };
    let out = run(Some("nowhere/libmysqlclient.so"));
    let text = stdout(&out);
    let start = "write the address as in `mysql://user:password@host/database`\n`0` is not a port\n\
                 there is no support for `color` in an address of MySQL\n\
                 `ssl-mode` is `disabled`, `preferred`, `required`, `verify_ca` or `verify_identity`\n\
                 cannot load the client library of MySQL from \"nowhere/libmysqlclient.so\", \
                 which `ISIMUD_MYSQL_LIBRARY` names";
    assert!(text.starts_with(start), "{text}{}", stderr(&out));
    let Some(address) = server("ISIMUD_TEST_MYSQL") else {
        return;
    };
    let out = stdout(&run(None));
    let last = out.lines().last().unwrap();
    assert!(
        last.starts_with("cannot open \"shop\": Can't connect to"),
        "{last}"
    );
    assert!(!last.contains("secret"), "{last}");
    // The server signs its certificate itself, so nobody else says that it is the right one.
    let text = format!(
        r#"levelDefine: high
import std.db
fn attempt(address: string):
    try: println(db.open(address).rows("select variable_value <> '' as is_on from performance_schema.session_status where variable_name = 'Ssl_cipher'").first().bool("is_on"))
    except error: println(error)
attempt("{address}")
attempt("{address}?ssl-mode=required")
attempt("{address}?ssl-mode=verify_identity&ssl-ca=nowhere.pem")
attempt("{}")
"#,
        address.replace("secret", "wrong")
    );
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = stdout(&run(None));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert_eq!(lines[..2], ["true", "true"], "{out}");
    assert!(lines[2].starts_with("cannot open \"shop\": "), "{out}");
    assert!(
        lines[3].starts_with("cannot open \"shop\": Access denied for user 'isimud'"),
        "{out}"
    );
}
