# Classes

A class makes objects: values with fields and with functions of their own, called methods. A method takes the object as `self`:

<!-- high -->

```isimud
class Counter:
    name: string
    count: int = 0

    fn add(self, amount: int):
        self.count += amount

apples = Counter(name: "apples")
apples.add(3)
apples.add(2)
println("{apples.count} {apples.name}")
```

```output
5 apples
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Counter {
    name: string
    count: int = 0

    fn void add(self, amount: int) {
        self.count += amount
    }
}

fn main() {
    let apples = Counter(name: "apples")
    apples.add(3)
    apples.add(2)
    println("{apples.count} {apples.name}")
}
```

```output
5 apples
```

<!-- low -->

```isimud
levelDefine: low

class Counter {
    count: i32 = 0

    fn void add(self, amount: i32) {
        self.count += amount
    }
}

fn main() {
    let apples: Counter = Counter()
    apples.add(3)
    apples.add(2)
    println(apples.count)
}
```

```output
5
```

<!-- all -->

A field with a value after `=` can be left out when the object is made.

## Objects are shared

This is what sets a class apart from a [struct](structs.md). Another variable, a list or a function that gets an object gets the same one, not a copy:

<!-- high -->

```isimud
class Light:
    is_on: bool = false

fn turn_on(light: Light):
    light.is_on = true

kitchen = Light()
same = kitchen
turn_on(same)
println(kitchen.is_on, same == kitchen, Light() == kitchen)
```

```output
true true false
```

<!-- medium -->

```isimud
levelDefine: medium

class Light { is_on: bool = false }

fn void turn_on(light: Light) { light.is_on = true }

fn main() {
    let kitchen = Light()
    let same = kitchen
    turn_on(same)
    println("{kitchen.is_on} {same == kitchen} {Light() == kitchen}")
}
```

```output
true true false
```

<!-- low -->

```isimud
levelDefine: low

class Light { is_on: bool = false }

fn void turn_on(light: Light) { light.is_on = true }

fn main() {
    let kitchen: Light = Light()
    let same: Light = kitchen
    turn_on(same)
    println("{kitchen.is_on} {same == kitchen} {Light() == kitchen}")
}
```

```output
true true false
```

<!-- all -->

`==` tells whether both are the same object. Use a struct for a value, such as a point or a date, and a class for a thing that changes and that several parts of a program use, such as an account.

## Make an object with init

`init` runs when an object is made. It takes the values in the parentheses and has to give every field one:

<!-- high -->

```isimud
class Account:
    owner: string
    balance: float

    fn init(self, owner: string, first_deposit: float):
        if first_deposit < 0: raise "a deposit cannot be negative"
        self.owner = owner
        self.balance = first_deposit

account = Account("Ana", 50)
println("{account.owner} has {account.balance}")

try:
    Account("Leo", -5)
except error:
    println(error)
```

```output
Ana has 50.0
a deposit cannot be negative
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Account {
    owner: string
    balance: float

    fn init(self, owner: string, first_deposit: float) {
        self.owner = owner
        self.balance = first_deposit
    }
}

fn main() {
    let account = Account("Ana", 50)
    println("{account.owner} has {account.balance}")
}
```

```output
Ana has 50.0
```

<!-- low -->

```isimud
levelDefine: low

class Account {
    number: u32
    balance: i64

    fn init(self, number: u32, first_deposit: i64) {
        self.number = number
        self.balance = first_deposit
    }
}

fn main() {
    let account: Account = Account(7, 50)
    println("{account.number} has {account.balance}")
}
```

```output
7 has 50
```

<!-- all -->

Without an `init`, the fields are given by name, as in the first example.

## Hide what is inside

A `private` member is for the methods of the class only. So nothing else can bring an object into a state that makes no sense:

<!-- high -->

```isimud error
class Account:
    private balance: int = 0

    fn deposit(self, amount: int):
        self.balance += amount

account = Account()
account.deposit(10)
account.balance = 1000000
```

```output
error: field `balance` of `Account` is private
 --> main.imud:9:9
  |
9 | account.balance = 1000000
  |         ^^^^^^^
```

<!-- medium -->

```isimud error
levelDefine: medium

class Account {
    private balance: int = 0

    fn void deposit(self, amount: int) { self.balance += amount }
}

fn main() {
    let account = Account()
    account.deposit(10)
    account.balance = 1000000
}
```

```output
error: field `balance` of `Account` is private
  --> main.imud:12:13
   |
12 |     account.balance = 1000000
   |             ^^^^^^^
```

<!-- low -->

```isimud error
levelDefine: low

class Account {
    private balance: i64 = 0

    fn void deposit(self, amount: i64) { self.balance += amount }
}

fn main() {
    let account: Account = Account()
    account.deposit(10)
    account.balance = 1000000
}
```

```output
error: field `balance` of `Account` is private
  --> main.imud:12:13
   |
12 |     account.balance = 1000000
   |             ^^^^^^^
```

<!-- all -->

| Word | Who can use the member |
| --- | --- |
| `private` | The class |
| `protected` | The class and those that [extend](inheritance.md) it |
| none | The whole file |
| `public` | Other files too |

Methods and `init` can have these words as well.

## Functions and constants of the class

A function in a class that takes no `self` belongs to the class and not to an object. It is a good place for another way to make one, often called a factory:

<!-- high -->

```isimud
class Color:
    const MOST = 255
    red: int
    green: int
    blue: int

    fn gray(amount: int) -> Color:
        light = min(amount, Color.MOST)
        return Color(red: light, green: light, blue: light)

fog = Color.gray(300)
println(fog.red, Color.MOST)
```

```output
255 255
```

<!-- medium -->

```isimud
levelDefine: medium

class Color {
    const MOST = 255
    red: int
    green: int
    blue: int

    fn Color gray(amount: int) {
        let light = amount if amount < Color.MOST else Color.MOST
        return Color(red: light, green: light, blue: light)
    }
}

fn main() {
    let fog = Color.gray(300)
    println("{fog.red} {Color.MOST}")
}
```

```output
255 255
```

<!-- low -->

```isimud
levelDefine: low

class Color {
    const MOST: i32 = 255
    red: i32
    green: i32
    blue: i32

    fn Color gray(amount: i32) {
        let light: i32 = amount if amount < Color.MOST else Color.MOST
        return Color(red: light, green: light, blue: light)
    }
}

fn main() {
    let fog: Color = Color.gray(300)
    println("{fog.red} {Color.MOST}")
}
```

```output
255 255
```

<!-- all -->

## An object or nothing

`Node?` is the type of a variable that holds a `Node` or `null`. This is how objects form chains and trees:

<!-- high -->

```isimud
class Node:
    value: int
    next: Node?

first = Node(value: 1, next: Node(value: 2))
at: Node? = first
while at != null:
    println(at.value)
    at = at.next
```

```output
1
2
```

<!-- medium -->

```isimud
levelDefine: medium

class Node {
    value: int
    next: Node?
}

fn main() {
    let first = Node(value: 1, next: Node(value: 2))
    var at: Node? = first
    while at != null {
        println(at.value)
        at = at.next
    }
}
```

```output
1
2
```

<!-- low -->

```isimud
levelDefine: low

class Node {
    value: i32
    next: Node?
}

fn main() {
    let first: Node = Node(value: 1, next: Node(value: 2))
    var at: Node? = first
    while at != null {
        println(at.value)
        at = at.next
    }
}
```

```output
1
2
```

<!-- all -->

Such a field starts as `null` if it gets no value. Using a `null` as an object stops the program with a [panic](errors.md) that names the line.

## When an object ends

An object is freed as soon as nothing leads to it. `drop` runs right before, to close or give back what the object has:

<!-- high -->

```isimud
class Door:
    name: string
    fn drop(self): println("{self.name} closes")

fn visit():
    door = Door(name: "The front door")
    println("inside")

visit()
println("outside")
```

```output
inside
The front door closes
outside
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Door {
    name: string
    fn void drop(self) { println("{self.name} closes") }
}

fn void visit() {
    let door = Door(name: "The front door")
    println("inside")
}

fn main() {
    visit()
    println("outside")
}
```

```output
inside
The front door closes
outside
```

<!-- low -->

```isimud
levelDefine: low

class Door {
    number: i32
    fn void drop(self) { println("door {self.number} closes") }
}

fn void visit() {
    let door: Door = Door(number: 3)
    println("inside")
}

fn main() {
    visit()
    println("outside")
}
```

```output
inside
door 3 closes
outside
```

<!-- all -->

Objects can also lead back to themselves, such as a parent that has its children, which have their parent. Isimud finds and frees those too, but later: when there are many objects, or when the program ends. If the moment of a `drop` matters, set one side to `null` first.
