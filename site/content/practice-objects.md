# Practice: objects

Activities about tuples, methods, classes, interfaces and types in brackets.

Write each program in a file and start it with `isimud run`. Compare what it prints with what is here, and only then look at the solution. There are other good ways to write most of them.

What you finish is kept in this browser.

## Shared or copied

<!-- high -->

```isimud predict
struct Point:
    x: int

class Mover:
    x: int

point = Point(x: 1)
other_point = point
other_point.x = 5

mover = Mover(x: 1)
other_mover = mover
other_mover.x = 5

println(point.x, mover.x)
```

```output
1 5
```

<!-- medium -->

```isimud predict
levelDefine: medium

struct Point { x: int }
class Mover { x: int }

fn main() {
    let point = Point(x: 1)
    var other_point = point
    other_point.x = 5

    let mover = Mover(x: 1)
    let other_mover = mover
    other_mover.x = 5

    println("{point.x} {mover.x}")
}
```

```output
1 5
```

<!-- low -->

```isimud predict
levelDefine: low

struct Point { x: i32 }
class Mover { x: i32 }

fn main() {
    let point: Point = Point(x: 1)
    var other_point: Point = point
    other_point.x = 5

    let mover: Mover = Mover(x: 1)
    let other_mover: Mover = mover
    other_mover.x = 5

    println("{point.x} {mover.x}")
}
```

```output
1 5
```

<!-- all -->

## Which method runs

<!-- high -->

```isimud predict
class Machine:
    fn name(self): return "machine"
    fn start(self): println("the {self.name()} starts")

class Robot(Machine):
    fn name(self): return "robot"

machines: list[Machine] = [Machine(), Robot()]
for machine in machines: machine.start()
```

```output
the machine starts
the robot starts
```

<!-- medium -->

```isimud predict
levelDefine: medium
import std.string

class Machine {
    fn string name(self) { return "machine" }
    fn void start(self) { println("the {self.name()} starts") }
}

class Robot(Machine) {
    fn string name(self) { return "robot" }
}

fn main() {
    let machines: list[Machine] = [Machine(), Robot()]
    for machine in machines { machine.start() }
}
```

```output
the machine starts
the robot starts
```

<!-- low -->

```isimud predict
levelDefine: low

class Machine {
    fn i32 arms(self) { return 0 }
    fn void start(self) { println("{self.arms()} arms start") }
}

class Robot(Machine) {
    fn i32 arms(self) { return 2 }
}

fn main() {
    let machines: list[Machine] = [Machine(), Robot()]
    for machine in machines { machine.start() }
}
```

```output
0 arms start
2 arms start
```

<!-- all -->

## Smallest and largest

Write a function that goes through a list of numbers once and returns the smallest and the largest. Use it with `[4, 19, 7, 12]`.

```hint
Return a tuple. Start with the first element as both.
```

<!-- high -->

```isimud solution
fn ends(numbers: list[int]):
    low, high = numbers[0], numbers[0]
    for n in numbers:
        if n < low: low = n
        if n > high: high = n
    return low, high

low, high = ends([4, 19, 7, 12])
println("from {low} to {high}")
```

```output
from 4 to 19
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn (int, int) ends(numbers: list[int]) {
    var low = numbers[0]
    var high = numbers[0]
    for n in numbers {
        if n < low { low = n }
        if n > high { high = n }
    }
    return (low, high)
}

fn main() {
    let (low, high) = ends([4, 19, 7, 12])
    println("from {low} to {high}")
}
```

```output
from 4 to 19
```

<!-- low -->

```isimud solution
levelDefine: low

fn (i32, i32) ends(numbers: list[i32]) {
    var low: i32 = numbers[0]
    var high: i32 = numbers[0]
    for n in numbers {
        if n < low { low = n }
        if n > high { high = n }
    }
    return (low, high)
}

fn main() {
    let (low: i32, high: i32) = ends([4, 19, 7, 12])
    println("from {low} to {high}")
}
```

```output
from 4 to 19
```

<!-- all -->

## An account that never goes below zero

Write a class for an account with a balance that nothing else can change. It has a method to deposit and one to withdraw, which refuses to take more than there is. Deposit 100, withdraw 30, then try to withdraw 500.

```hint
Make the balance `private`. The method to withdraw can return a `bool` that says whether it worked.
```

<!-- high -->

```isimud solution
class Account:
    private balance: int = 0

    fn deposit(self, amount: int): self.balance += amount

    fn withdraw(self, amount: int) -> bool:
        if amount > self.balance: return false
        self.balance -= amount
        return true

    fn show(self): println("The balance is {self.balance}")

account = Account()
account.deposit(100)
println(account.withdraw(30))
println(account.withdraw(500))
account.show()
```

```output
true
false
The balance is 70
```

<!-- medium -->

```isimud solution
levelDefine: medium

class Account {
    private balance: int = 0

    fn void deposit(self, amount: int) { self.balance += amount }

    fn bool withdraw(self, amount: int) {
        if amount > self.balance { return false }
        self.balance -= amount
        return true
    }

    fn void show(self) { println("The balance is {self.balance}") }
}

fn main() {
    let account = Account()
    account.deposit(100)
    println(account.withdraw(30))
    println(account.withdraw(500))
    account.show()
}
```

```output
true
false
The balance is 70
```

<!-- low -->

```isimud solution
levelDefine: low

class Account {
    private balance: i64 = 0

    fn void deposit(self, amount: i64) { self.balance += amount }

    fn bool withdraw(self, amount: i64) {
        if amount > self.balance { return false }
        self.balance -= amount
        return true
    }

    fn void show(self) { println("The balance is {self.balance}") }
}

fn main() {
    let account: Account = Account()
    account.deposit(100)
    println(account.withdraw(30))
    println(account.withdraw(500))
    account.show()
}
```

```output
true
false
The balance is 70
```

<!-- all -->

## A queue for any type

In a queue, who comes first leaves first. Write a class that takes a type and has methods to enter, to leave and to tell how many wait. Let 1, 2 and 3 enter, and two of them leave.

```hint
Keep the elements in a private list. `items.pop(0)` takes out the first one and gives it.
```

<!-- high -->

```isimud solution
class Queue[T]:
    private items: list[T] = []
    fn enter(self, item: T): self.items.append(item)
    fn leave(self) -> T: return self.items.pop(0)
    fn size(self) -> int: return len(self.items)

queue = Queue[int]()
for n in 1..=3: queue.enter(n)
println(queue.leave())
println(queue.leave())
println("{queue.size()} still waits")
```

```output
1
2
1 still waits
```

<!-- medium -->

```isimud solution
levelDefine: medium

class Queue[T] {
    private items: list[T] = []
    fn void enter(self, item: T) { self.items.append(item) }
    fn T leave(self) { return self.items.pop(0) }
    fn int size(self) { return len(self.items) }
}

fn main() {
    let queue = Queue[int]()
    for n in 1..=3 { queue.enter(n) }
    println(queue.leave())
    println(queue.leave())
    println("{queue.size()} still waits")
}
```

```output
1
2
1 still waits
```

<!-- low -->

```isimud solution
levelDefine: low

class Queue[T] {
    private items: list[T] = []
    fn void enter(self, item: T) { self.items.append(item) }
    fn T leave(self) { return self.items.pop(0) }
    fn i64 size(self) { return len(self.items) }
}

fn main() {
    let queue: Queue[i32] = Queue[i32]()
    for n in 1..=3 { queue.enter(n) }
    println(queue.leave())
    println(queue.leave())
    println("{queue.size()} still waits")
}
```

```output
1
2
1 still waits
```

<!-- all -->

## A tree that sorts

In a search tree, smaller values are on the left of a node and the others on its right. Write a class for the nodes with a method that adds a value and one that prints all of them in order. Add 5, 2, 8, 1 and 9.

```hint
The fields are `left: Node?` and `right: Node?`. To print in order, print what is on the left, then the value, then what is on the right.
```

<!-- high -->

```isimud solution
class Node:
    value: int
    left: Node?
    right: Node?

    fn add(self, value: int):
        if value < self.value:
            if self.left == null: self.left = Node(value: value)
            else: self.left.add(value)
        else:
            if self.right == null: self.right = Node(value: value)
            else: self.right.add(value)

    fn show(self):
        if self.left != null: self.left.show()
        println(self.value)
        if self.right != null: self.right.show()

root = Node(value: 5)
for n in [2, 8, 1, 9]: root.add(n)
root.show()
```

```output
1
2
5
8
9
```

<!-- medium -->

```isimud solution
levelDefine: medium

class Node {
    value: int
    left: Node?
    right: Node?

    fn void add(self, value: int) {
        if value < self.value {
            if self.left == null { self.left = Node(value: value) } else { self.left.add(value) }
        } else {
            if self.right == null { self.right = Node(value: value) } else { self.right.add(value) }
        }
    }

    fn void show(self) {
        if self.left != null { self.left.show() }
        println(self.value)
        if self.right != null { self.right.show() }
    }
}

fn main() {
    let root = Node(value: 5)
    for n in [2, 8, 1, 9] { root.add(n) }
    root.show()
}
```

```output
1
2
5
8
9
```

<!-- low -->

```isimud solution
levelDefine: low

class Node {
    value: i32
    left: Node?
    right: Node?

    fn void add(self, value: i32) {
        if value < self.value {
            if self.left == null { self.left = Node(value: value) } else { self.left.add(value) }
        } else {
            if self.right == null { self.right = Node(value: value) } else { self.right.add(value) }
        }
    }

    fn void show(self) {
        if self.left != null { self.left.show() }
        println(self.value)
        if self.right != null { self.right.show() }
    }
}

fn main() {
    let root: Node = Node(value: 5)
    for n in [2, 8, 1, 9] { root.add(n) }
    root.show()
}
```

```output
1
2
5
8
9
```

<!-- all -->

For larger programs, read the [examples](examples.md) and change them.
