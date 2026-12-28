# Types that take types

A `list[int]` and a `list[string]` work the same way, only with other elements. Your own types can do that too. The names in brackets stand for types that are chosen later:

<!-- high -->

```isimud
struct Pair[A, B]:
    left: A
    right: B

fn swap[A, B](pair: Pair[A, B]) -> Pair[B, A]:
    return Pair(left: pair.right, right: pair.left)

println(swap(Pair(left: "age", right: 30)))
```

```output
Pair(left: 30, right: "age")
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

struct Pair[A, B] {
    left: A
    right: B
}

fn Pair[B, A] swap[A, B](pair: Pair[A, B]) {
    return Pair(left: pair.right, right: pair.left)
}

fn main() {
    println(swap(Pair(left: "age", right: 30)))
}
```

```output
Pair(left: 30, right: "age")
```

<!-- low -->

```isimud
levelDefine: low

struct Pair[A, B] {
    left: A
    right: B
}

fn Pair[B, A] swap[A, B](pair: Pair[A, B]) {
    return Pair(left: pair.right, right: pair.left)
}

fn main() {
    let pair: Pair[i32, bool] = Pair(left: 30, right: true)
    println(swap(pair))
}
```

```output
Pair(left: true, right: 30)
```

<!-- all -->

The values tell the compiler which types to use. Where they cannot, write them, as in `Pair[int, string](...)`.

The compiler makes the code for each combination of types that a program uses, so it runs as fast as if you had written each by hand.

## Classes and enums

They take types in the same way:

<!-- high -->

```isimud
class Stack[T]:
    private items: list[T] = []
    fn push(self, item: T): self.items.append(item)
    fn pop(self) -> T: return self.items.pop()
    fn size(self) -> int: return len(self.items)

words = Stack[string]()
words.push("first")
words.push("second")
println(words.pop(), words.size())
```

```output
second 1
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Stack[T] {
    private items: list[T] = []
    fn void push(self, item: T) { self.items.append(item) }
    fn T pop(self) { return self.items.pop() }
    fn int size(self) { return len(self.items) }
}

fn main() {
    let words = Stack[string]()
    words.push("first")
    words.push("second")
    println("{words.pop()} {words.size()}")
}
```

```output
second 1
```

<!-- low -->

```isimud
levelDefine: low

class Stack[T] {
    private items: list[T] = []
    fn void push(self, item: T) { self.items.append(item) }
    fn T pop(self) { return self.items.pop() }
    fn i64 size(self) { return len(self.items) }
}

fn main() {
    let numbers: Stack[i32] = Stack[i32]()
    numbers.push(10)
    numbers.push(20)
    println("{numbers.pop()} {numbers.size()}")
}
```

```output
20 1
```

<!-- all -->

A class can [extend](inheritance.md) one that takes types, as in `class Stack[T](Container[T])` or `class Words(Stack[string])`.

A method can take types of its own. A call gives them after its name, or leaves them out if the arguments tell them:

<!-- high -->

```isimud
class Shelf[T]:
    items: list[T]
    fn with_label[L](self, label: L) -> (L, int): return (label, len(self.items))

shelf = Shelf[string](items: ["a", "b"])
println(shelf.with_label[float](1))
println(shelf.with_label("books"))
```

```output
(1.0, 2)
("books", 2)
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Shelf[T] {
    items: list[T]
    fn (L, int) with_label[L](self, label: L) { return (label, len(self.items)) }
}

fn main() {
    let shelf = Shelf[string](items: ["a", "b"])
    println(shelf.with_label[float](1))
    println(shelf.with_label("books"))
}
```

```output
(1.0, 2)
("books", 2)
```

<!-- low -->

```isimud
levelDefine: low
import std.string

class Shelf[T] {
    items: list[T]
    fn (L, i64) with_label[L](self, label: L) { return (label, len(self.items) as i64); }
}

fn main() {
    let shelf: Shelf[string] = Shelf[string](items: ["a", "b"]);
    println(shelf.with_label::<f64>(1));
    println(shelf.with_label("books"));
}
```

```output
(1.0, 2)
("books", 2)
```

<!-- all -->

## Ask for something

A function may need more than any type gives it. After a `:` comes the [interface](interfaces.md) that the type must have:

<!-- high -->

```isimud
interface Comparable[T]:
    fn is_less(self, other: T) -> bool

struct Player(Comparable[Player]):
    name: string
    points: int
    fn is_less(self, other: Player) -> bool: return self.points < other.points

fn best[T: Comparable[T]](items: list[T]) -> T:
    found = items[0]
    for item in items:
        if found.is_less(item): found = item
    return found

println(best([Player(name: "Ana", points: 7), Player(name: "Leo", points: 9)]).name)
```

```output
Leo
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

interface Comparable[T] { fn bool is_less(self, other: T) }

struct Player(Comparable[Player]) {
    name: string
    points: int
    fn bool is_less(self, other: Player) { return self.points < other.points }
}

fn T best[T: Comparable[T]](items: list[T]) {
    var found = items[0]
    for item in items {
        if found.is_less(item) { found = item }
    }
    return found
}

fn main() {
    println(best([Player(name: "Ana", points: 7), Player(name: "Leo", points: 9)]).name)
}
```

```output
Leo
```

<!-- low -->

```isimud
levelDefine: low

interface Comparable[T] { fn bool is_less(self, other: T) }

struct Task(Comparable[Task]) {
    id: i32
    priority: i32
    fn bool is_less(self, other: Task) { return self.priority < other.priority }
}

fn T best[T: Comparable[T]](items: list[T]) {
    var found: T = items[0]
    for item in items {
        if found.is_less(item) { found = item }
    }
    return found
}

fn main() {
    let tasks: list[Task] = [Task(id: 1, priority: 3), Task(id: 2, priority: 8)]
    println(best(tasks).id)
}
```

```output
2
```

<!-- all -->

A type without the interface is then an error where the function is called, with a message about what is missing. `[T: Named + Priced]` asks for two.
