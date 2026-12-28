# Looking at types

Some code should work with any struct or class: writing a value to a file, showing it while looking for a mistake, comparing two of them. For this, a program can go through the fields of a value.

## The fields of a value

`for field in fields(item)` has one round for each field. `field.name` is its name as text, and `field.value` its value:

<!-- high -->

```isimud
struct User:
    name: string
    age: int
    tags: list[string]

fn show(item):
    println(type_name(item))
    for field in fields(item):
        println("  {field.name} = {field.value}")

show(User(name: "Ana", age: 31, tags: ["admin"]))
```

```output
User
  name = Ana
  age = 31
  tags = ["admin"]
```

<!-- medium -->

```isimud
levelDefine: medium

struct Size {
    width: int
    height: float
}

fn show[T](item: T) {
    println(type_name(item))
    for field in fields(item) {
        println("  {field.name} = {field.value}")
    }
}

fn main() {
    show(Size(width: 2, height: 1.5))
}
```

```output
Size
  width = 2
  height = 1.5
```

<!-- low -->

```isimud
levelDefine: low

struct Header {
    kind: u8
    size: u32
    flags: [u8; 2]
}

fn main() {
    let header: Header = Header(kind: 1, size: 70000, flags: [0, 1])
    println(type_name(header))
    for field in fields(header) {
        println("  {field.name} = {field.value}")
    }
}
```

```output
Header
  kind = 1
  size = 70000
  flags = [0, 1]
```

<!-- all -->

The compiler writes the rounds out, one after another, as if you had named each field. Nothing is looked up while the program runs, so this is as fast as writing it by hand.

`break`, `continue` and names for loops work as in any other `for`. Objects of a class that [extends](inheritance.md) another have the fields of both. An enum has no fields; use [`match`](enums.md) there.

## Each round has its own types

`field.value` has the type of its field, so the body must make sense for all of them. This does not, as text has no half:

<!-- high -->

```isimud error
struct User:
    name: string
    age: int

for field in fields(User(name: "Ana", age: 31)):
    println(field.value / 2)
```

```output
error: operator `/` cannot be applied to `string` and `int`
 --> main.imud:6:13
  |
6 |     println(field.value / 2)
  |             ^^^^^^^^^^^^^^^
  = help: here `field.name` is `name`, of type `string`
```

<!-- medium -->

```isimud error
levelDefine: medium
import std.string

struct User {
    name: string
    age: int
}

fn main() {
    for field in fields(User(name: "Ana", age: 31)) {
        println(field.value / 2)
    }
}
```

```output
error: operator `/` cannot be applied to `string` and `int`
  --> main.imud:11:17
   |
11 |         println(field.value / 2)
   |                 ^^^^^^^^^^^^^^^
   = help: here `field.name` is `name`, of type `string`
```

<!-- low -->

```isimud error
levelDefine: low

struct Switch {
    is_on: bool
    count: i32
}

fn main() {
    for field in fields(Switch(is_on: true, count: 31)) {
        println(field.value / 2)
    }
}
```

```output
error: operator `/` cannot be applied to `bool` and `i32`
  --> main.imud:10:17
   |
10 |         println(field.value / 2)
   |                 ^^^^^^^^^^^^^^^
   = help: here `field.name` is `is_on`, of type `bool`
```

<!-- all -->

To treat types differently, put the value in an [`any`](any.md) and ask with `match`:

<!-- high -->

```isimud
struct User:
    name: string
    age: int
    is_admin: bool

fn encode(value: any) -> string:
    match value:
        string as text: return "'{text}'"
        int as number: return "{number}"
        bool as yes: return "{yes}"
        else: return "null"

fn describe(item) -> string:
    parts: list[string] = []
    for field in fields(item):
        parts.append(field.name + ": " + encode(field.value))
    return ", ".join(parts)

println(describe(User(name: "Ana", age: 31, is_admin: true)))
```

```output
name: 'Ana', age: 31, is_admin: true
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

struct User {
    name: string
    age: int
}

fn string encode(value: any) {
    match value {
        string as text => { return "'{text}'" }
        int as number => { return "{number}" }
        else => { return "null" }
    }
}

fn main() {
    for field in fields(User(name: "Ana", age: 31)) {
        println(field.name + ": " + encode(field.value))
    }
}
```

```output
name: 'Ana'
age: 31
```

<!-- low -->

```isimud
levelDefine: low

struct Switch {
    is_on: bool
    count: i32
}

fn show(value: any) {
    match value {
        bool as is_on => { println(is_on) }
        i32 as count => { println(count + 1) }
        else => { println("something else") }
    }
}

fn main() {
    for field in fields(Switch(is_on: true, count: 31)) {
        show(field.value)
    }
}
```

```output
true
32
```

<!-- all -->

## What stays hidden

A `for` over the fields only has those that you could name in the same place. Outside a class, its `private` and `protected` fields are left out. In another file only the `public` ones are there:

<!-- high -->

```isimud
class Account:
    owner: string
    private balance: int = 100

    fn report(self):
        for field in fields(self):
            println("inside: {field.name}")

account = Account(owner: "Ana")
for field in fields(account):
    println("outside: {field.name}")
account.report()
```

```output
outside: owner
inside: owner
inside: balance
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Account {
    owner: string
    private balance: int = 100

    fn report(self) {
        for field in fields(self) {
            println("inside: {field.name}")
        }
    }
}

fn main() {
    let account = Account(owner: "Ana")
    for field in fields(account) {
        println("outside: {field.name}")
    }
    account.report()
}
```

```output
outside: owner
inside: owner
inside: balance
```

<!-- low -->

```isimud
levelDefine: low

class Counter {
    step: i32
    private total: i32 = 100

    fn report(self) {
        for field in fields(self) {
            println("inside: {field.name}")
        }
    }
}

fn main() {
    let counter: Counter = Counter(step: 2)
    for field in fields(counter) {
        println("outside: {field.name}")
    }
    counter.report()
}
```

```output
outside: step
inside: step
inside: total
```

<!-- all -->

## Only for reading

`field` stands for a field and is not a value itself. It cannot be kept in a list, and giving `field.value` another value is an error. To change a field, write its name.

## A struct from its fields

`build` goes the other way: it makes a struct from something that knows a value for each name. For every field it calls the method with the name of its type, which is `int`, `float`, `decimal`, `bool` or `string`, and gives it the name of the field:

<!-- high -->

```isimud
class Settings:
    values: map[string, string]

    fn init(self, values: map[string, string]):
        self.values = values
    fn string(self, name: string) -> string: return self.values[name]
    fn int(self, name: string) -> int: return int(self.values[name])

struct Server:
    host: string
    port: int

settings = Settings({"host": "localhost", "port": "8080"})
server = build[Server](settings)
println(server)
```

```output
Server(host: "localhost", port: 8080)
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

struct Settings {
    values: map[string, string]

    fn string string(self, name: string) { return self.values[name] }
    fn int int(self, name: string) throws { return int(self.values[name]) }
}

struct Server {
    host: string
    port: int
}

fn main() throws {
    let settings = Settings(values: {"host": "localhost", "port": "8080"})
    let server = build[Server](settings)
    println(server)
}
```

```output
Server(host: "localhost", port: 8080)
```

<!-- low -->

```isimud
levelDefine: low
import std.string

struct Settings {
    values: map[string, string]

    fn string string(self, name: string) { return self.values[name]; }
    fn i64 int(self, name: string) throws { return self.values[name].parse::<i64>(); }
}

struct Server {
    host: string
    port: u16
}

fn main() throws {
    let settings: Settings = Settings(values: {"host": "localhost", "port": "8080"});
    let server: Server = build::<Server>(settings);
    println(server);
}
```

```output
Server(host: "localhost", port: 8080)
```

<!-- all -->

`int` also fills the fields of other sizes, and the program stops if a number does not fit. Fields of other types cannot be filled this way.

A file can only build a struct whose fields it can use. A function that takes a type, such as `read[T]`, can also build a struct with private fields if the file that declares it gave it that type.
