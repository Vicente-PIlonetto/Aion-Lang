# Lists

A list holds any number of values of one type, in order:

<!-- high -->

```isimud
primes = [2, 3, 5]
primes.append(7)
println(primes)
println(len(primes))

for prime in primes:
    println(prime * 10)
```

```output
[2, 3, 5, 7]
4
20
30
50
70
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var primes = [2, 3, 5]
    primes.append(7)
    println(primes)
    println(len(primes))

    for prime in primes {
        println(prime * 10)
    }
}
```

```output
[2, 3, 5, 7]
4
20
30
50
70
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var primes: list[i32] = [2, 3, 5]
    primes.append(7)
    println(primes)
    println(len(primes))

    for prime in primes {
        println(prime * 10)
    }
}
```

```output
[2, 3, 5, 7]
4
20
30
50
70
```

<!-- high -->

`append` adds a value to the end, and `len` tells how many there are.

<!-- medium low -->

`append` adds a value to the end, and `len` tells how many there are. A list that changes has to be in a `var`.

<!-- all -->

## Elements

<!-- high -->

The first element has the index 0. A negative index counts from the end:

<!-- medium low -->

The first element has the index 0, and the last one `len(list) - 1`:

<!-- high -->

```isimud
names = ["Ana", "Bia", "Caio"]
println(names[0])
println(names[-1])
names[1] = "Bruna"
names[2] += "!"
println(names)
```

```output
Ana
Caio
["Ana", "Bruna", "Caio!"]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var scores = [70, 95, 82]
    println(scores[0])
    println(scores[len(scores) - 1])
    scores[1] = 90
    scores[2] += 5
    println(scores)
}
```

```output
70
82
[70, 90, 87]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var scores: list[i32] = [70, 95, 82]
    println(scores[0])
    println(scores[len(scores) - 1])
    scores[1] = 90
    scores[2] += 5
    println(scores)
}
```

```output
70
82
[70, 90, 87]
```

<!-- high -->

An index that is not in the list stops the program:

<!-- medium low -->

An index that is not in the list stops the program, and so does a negative one:

<!-- high -->

```isimud panic
names = ["Ana", "Bia"]
println(names[2])
```

```output
panic: index out of range at main.imud:2:15
```

<!-- medium -->

```isimud panic
levelDefine: medium

fn main() {
    let scores = [70, 95]
    println(scores[2])
}
```

```output
panic: index out of range at main.imud:5:20
```

<!-- low -->

```isimud panic
levelDefine: low

fn main() {
    let scores: list[i32] = [70, 95]
    println(scores[2])
}
```

```output
panic: index out of range at main.imud:5:20
```

<!-- all -->

## Add and remove

| Call | What it does |
| --- | --- |
| `items.append(value)` | Adds a value to the end |
| `items.insert(position, value)` | Adds a value before the element at a position |
| `items.pop()` | Removes the last element and gives it |
| `items.pop(position)` | Removes the element at a position and gives it |
| `items.remove(value)` | Removes the first element equal to a value |
| `items.clear()` | Removes everything |

<!-- high -->

```isimud
queue = ["Ana", "Bia", "Caio"]
queue.insert(0, "Davi")
println(queue.pop())
println(queue.pop(0))
queue.remove("Bia")
println(queue)
```

```output
Caio
Davi
["Ana"]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var queue = [10, 20, 30]
    queue.insert(0, 5)
    println(queue.pop())
    println(queue.pop(0))
    queue.remove(20)
    println(queue)
}
```

```output
30
5
[10]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var queue: list[i32] = [10, 20, 30]
    queue.insert(0, 5)
    println(queue.pop())
    println(queue.pop(0))
    queue.remove(20)
    println(queue)
}
```

```output
30
5
[10]
```

<!-- all -->

The program stops if `pop` finds no element there, or if `remove` does not find the value. The calls change a variable, so the list must be in one.

## Sort

`sort` puts numbers and strings in order, and `reverse` turns a list around:

<!-- high -->

```isimud
scores = [70, 95, 82]
scores.sort()
println(scores)
scores.reverse()
println(scores)
```

```output
[70, 82, 95]
[95, 82, 70]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var scores = [70, 95, 82]
    scores.sort()
    println(scores)
    scores.reverse()
    println(scores)
}
```

```output
[70, 82, 95]
[95, 82, 70]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var scores: list[i32] = [70, 95, 82]
    scores.sort()
    println(scores)
    scores.reverse()
    println(scores)
}
```

```output
[70, 82, 95]
[95, 82, 70]
```

<!-- all -->

Strings follow the codes of their characters: capital letters come before small ones, and letters with accents after both.

To sort by something else, such as a field, give a [function](functions.md) that takes an element and gives a number, a string or a tuple of them. Elements with the same one stay in their order:

<!-- high -->

```isimud
struct Person:
    name: string
    age: int

people = [Person(name: "Ana", age: 30), Person(name: "Bia", age: 25)]
people.sort(by: fn(person): person.age)
for person in people:
    println(person.name)
println(sorted(["ccc", "a", "bb"], by: fn(text): len(text)))
```

```output
Bia
Ana
["a", "bb", "ccc"]
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

struct Person { name: string; age: int }

fn main() {
    var people = [Person(name: "Ana", age: 30), Person(name: "Bia", age: 25)]
    people.sort(by: fn(person) { return person.age })
    for person in people { println(person.name) }
}
```

```output
Bia
Ana
```

<!-- low -->

```isimud
levelDefine: low

import std.string

struct Person { name: string; age: i32 }

fn main() {
    var people: list[Person] = [Person(name: "Ana", age: 30), Person(name: "Bia", age: 25)]
    people.sort(by: fn(person) { return person.age })
    for person in people { println(person.name) }
}
```

```output
Bia
Ana
```

<!-- all -->

## Join

`+` makes a new list out of two of the same type, and `+=` adds all the elements of one to a variable:

<!-- high -->

```isimud
morning = ["coffee", "bread"]
day = morning + ["soup"]
day += ["tea", "cake"]
println(day)
println(morning)
```

```output
["coffee", "bread", "soup", "tea", "cake"]
["coffee", "bread"]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let morning = [1, 2]
    var day = morning + [3]
    day += [4, 5]
    println(day)
    println(morning)
}
```

```output
[1, 2, 3, 4, 5]
[1, 2]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let morning: list[i32] = [1, 2]
    var day: list[i32] = morning + [3]
    day += [4, 5]
    println(day)
    println(morning)
}
```

```output
[1, 2, 3, 4, 5]
[1, 2]
```

<!-- all -->

## Search and compare

`contains` tells whether a value is in a list. `find` gives its position, or `-1`. `==` and `!=` compare whole lists:

<!-- high -->

```isimud
colors = ["red", "green", "blue"]
println(colors.contains("green"))
println(colors.find("blue"))
println(colors.find("pink"))
println(colors == ["red", "green", "blue"])
```

```output
true
2
-1
true
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let sizes = [38, 40, 42]
    println(sizes.contains(40))
    println(sizes.find(42))
    println(sizes.find(50))
    println(sizes == [38, 40, 42])
}
```

```output
true
2
-1
true
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let sizes: list[i32] = [38, 40, 42]
    println(sizes.contains(40))
    println(sizes.find(42))
    println(sizes.find(50))
    println(sizes == [38, 40, 42])
}
```

```output
true
2
-1
true
```

<!-- all -->

## Take a part

<!-- high -->

`items[a:b]` is a new list with the elements from `a` up to `b`, without `b`. Either end can be left out:

<!-- medium low -->

`items[a..b]` is a new list with the elements from `a` up to `b`, without `b`. `a..=b` includes it, and either end can be left out:

<!-- high -->

```isimud
items = [10, 20, 30, 40, 50]
println(items[1:3])
println(items[:2])
println(items[-2:])
```

```output
[20, 30]
[10, 20]
[40, 50]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let items = [10, 20, 30, 40, 50]
    println(items[1..3])
    println(items[..2])
    println(items[len(items) - 2..])
}
```

```output
[20, 30]
[10, 20]
[40, 50]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let items: list[i32] = [10, 20, 30, 40, 50]
    println(items[1..3])
    println(items[..2])
    println(items[len(items) - 2..])
}
```

```output
[20, 30]
[10, 20]
[40, 50]
```

<!-- high -->

A position outside the list stands for the nearest end. `items[1..3]`, as the other levels write it, also works.

<!-- medium low -->

A position outside the list, or a negative one, stops the program.

<!-- all -->

## Empty lists

<!-- high -->

An empty list takes its type from what the function does with it:

```isimud
squares = []
for i in 1..=4:
    squares.append(i * i)
println(squares)
```

```output
[1, 4, 9, 16]
```

Where nothing tells, write the type: `list[int]` is a list of `int`.

<!-- medium -->

An empty list needs its type: `list[int]` is a list of `int`.

<!-- low -->

An empty list takes the type of the variable, as any other:

<!-- high -->

```isimud
scores: list[float] = []
println(len(scores))
```

```output
0
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var squares: list[int] = []
    for i in 1..=4 {
        squares.append(i * i)
    }
    println(squares)
}
```

```output
[1, 4, 9, 16]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var squares: list[i32] = []
    for i in 1..=4 {
        squares.append(i * i)
    }
    println(squares)
}
```

```output
[1, 4, 9, 16]
```

<!-- all -->

## Lists are copied

Like [structs](structs.md), lists are values. Changing a copy leaves the original alone:

<!-- high -->

```isimud
a = [1, 2]
b = a
b.append(3)
println("{a} {b}")
```

```output
[1, 2] [1, 2, 3]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let a = [1, 2]
    var b = a
    b.append(3)
    println("{a} {b}")
}
```

```output
[1, 2] [1, 2, 3]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let a: list[i32] = [1, 2]
    var b: list[i32] = a
    b.append(3)
    println("{a} {b}")
}
```

```output
[1, 2] [1, 2, 3]
```

<!-- all -->

The same goes for functions. One that changes a list has to return it:

<!-- high -->

```isimud
items = with_total([10, 20])
println(items)

fn with_total(items):
    total = 0
    for item in items: total += item
    items.append(total)
    return items
```

```output
[10, 20, 30]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println(with_total([10, 20]))
}

fn list[int] with_total(items: list[int]) {
    var result = items
    var total = 0
    for item in items { total += item }
    result.append(total)
    return result
}
```

```output
[10, 20, 30]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println(with_total([10, 20]))
}

fn list[i32] with_total(items: list[i32]) {
    var result: list[i32] = items
    var total: i32 = 0
    for item in items { total += item }
    result.append(total)
    return result
}
```

```output
[10, 20, 30]
```

<!-- all -->

The elements are only copied when a list changes while something else still uses the same one, so passing a long list to a function that reads it costs nothing.

For the same reason, `for` goes through the list as it was at the start, even if the loop changes the variable.

## Lists inside other types

The elements can be of any type, such as structs or other lists. A struct or enum can hold lists of itself, which makes a tree:

<!-- high -->

```isimud
enum Tree:
    Leaf(value: int)
    Branch(parts: list[Tree])

fn sum(tree: Tree) -> int:
    match tree:
        Leaf(value): return value
        Branch(parts):
            total = 0
            for part in parts: total += sum(part)
            return total

println(sum(Tree.Branch([Tree.Leaf(1), Tree.Branch([Tree.Leaf(2), Tree.Leaf(3)])])))

grid = [[0, 0], [0, 0]]
grid[1][0] = 5
println(grid)
```

```output
6
[[0, 0], [5, 0]]
```

<!-- medium -->

```isimud
levelDefine: medium

enum Tree {
    Leaf(value: int)
    Branch(parts: list[Tree])
}

fn main() {
    println(sum(Tree.Branch([Tree.Leaf(1), Tree.Branch([Tree.Leaf(2), Tree.Leaf(3)])])))

    var grid = [[0, 0], [0, 0]]
    grid[1][0] = 5
    println(grid)
}

fn int sum(tree: Tree) {
    match tree {
        Leaf(value) => return value
        Branch(parts) => {
            var total = 0
            for part in parts { total += sum(part) }
            return total
        }
    }
}
```

```output
6
[[0, 0], [5, 0]]
```

<!-- low -->

```isimud
levelDefine: low

enum Tree {
    Leaf(value: i32)
    Branch(parts: list[Tree])
}

fn main() {
    println(sum(Tree.Branch([Tree.Leaf(1), Tree.Branch([Tree.Leaf(2), Tree.Leaf(3)])])))

    var grid: list[list[i32]] = [[0, 0], [0, 0]]
    grid[1][0] = 5
    println(grid)
}

fn i32 sum(tree: Tree) {
    match tree {
        Leaf(value) => return value
        Branch(parts) => {
            var total: i32 = 0
            for part in parts { total += sum(part) }
            return total
        }
    }
}
```

```output
6
[[0, 0], [5, 0]]
```

<!-- all -->

## Lists from other values

A list can be made from another one in a single line. The `if` at the end is optional:

<!-- high -->

```isimud
numbers = [1, 2, 3, 4, 5, 6]
squares = [n * n for n in numbers]
even = [n for n in numbers if n % 2 == 0]
println(squares)
println(even)
```

```output
[1, 4, 9, 16, 25, 36]
[2, 4, 6]
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let numbers = [1, 2, 3, 4, 5, 6]
    let squares = [n * n for n in numbers]
    let even = [n for n in numbers if n % 2 == 0]
    println(squares)
    println(even)
}
```

```output
[1, 4, 9, 16, 25, 36]
[2, 4, 6]
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let numbers: list[i32] = [1, 2, 3, 4, 5, 6]
    let squares: list[i32] = [n * n for n in numbers]
    let even: list[i32] = [n for n in numbers if n % 2 == 0]
    println(squares)
    println(even)
}
```

```output
[1, 4, 9, 16, 25, 36]
[2, 4, 6]
```

<!-- all -->

A [map](maps.md) can be made in the same way: `{n: n * n for n in numbers}`.
