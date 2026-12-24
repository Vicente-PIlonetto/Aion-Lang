//! `std.db`, with the SQLite of the system.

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
    with_files(test, &[("t.aion", &text)], &["run", "t.aion"])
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
try: db.open_from("AION_NO_SUCH_VARIABLE")
except error: println(error)
env.set("AION_TEST_DB", "sqlite:shop.db")
println(db.open_from("AION_TEST_DB", read_only: true).rows("select 5 as x").first().int("x"))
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
there is no support for `oracle`; an address starts with `sqlite:`
the address has no path, as in `sqlite:shop.db`
the variable `AION_NO_SUCH_VARIABLE` is not set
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
    let out = with_files("db_medium", &[("t.aion", medium)], &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "User(name: \"Ana\", age: 30)\n1\n");
    let out = with_files("db_low", &[("t.aion", low)], &["run", "t.aion"]);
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
    let out = with_files("db_threads", &[("t.aion", text)], &["check", "t.aion"]);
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
    let out = with_files("db_thread_each", &[("t.aion", own)], &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "[0, 4950, 9900, 14850, 19800, 24750, 29700, 34650]\n"
    );
}
