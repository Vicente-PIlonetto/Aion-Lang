# Lists

A list holds any number of values of one type, in order:

```aion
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

`append` adds a value to the end, and `len` tells how many there are.

## Elements

The first element has the index 0. A negative index counts from the end:

```aion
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

An index that is not in the list stops the program:

```aion panic
names = ["Ana", "Bia"]
println(names[2])
```

```output
panic: index out of range at main.aion:2:15
```

In [medium and low files](levels.md), a negative index stops the program too.

## Add and remove

| Call | What it does |
| --- | --- |
| `items.append(value)` | Adds a value to the end |
| `items.insert(position, value)` | Adds a value before the element at a position |
| `items.pop()` | Removes the last element and gives it |
| `items.pop(position)` | Removes the element at a position and gives it |
| `items.remove(value)` | Removes the first element equal to a value |
| `items.clear()` | Removes everything |

```aion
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

The program stops if `pop` finds no element there, or if `remove` does not find the value. The calls change a variable, so the list must be in one.

## Sort

`sort` puts numbers and strings in order, and `reverse` turns a list around:

```aion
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

Strings follow the codes of their characters: capital letters come before small ones, and letters with accents after both.

## Join

`+` makes a new list out of two of the same type, and `+=` adds all the elements of one to a variable:

```aion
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

## Search and compare

`contains` tells whether a value is in a list. `find` gives its position, or `-1`. `==` and `!=` compare whole lists:

```aion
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

## Take a part

`items[a:b]` is a new list with the elements from `a` up to `b`, without `b`. Either end can be left out:

```aion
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

Medium and low files write `items[1..3]`, which also works here. In them a position outside the list, or a negative one, stops the program. In high-level files it stands for the nearest end.

## Empty lists

An empty list takes its type from what the function does with it:

```aion
squares = []
for i in 1..=4:
    squares.append(i * i)
println(squares)
```

```output
[1, 4, 9, 16]
```

Where nothing tells, write the type: `list[int]` is a list of `int`. Medium and low files always need it for an empty list.

```aion
scores: list[float] = []
println(len(scores))
```

```output
0
```

## Lists are copied

Like [structs](structs.md), lists are values. Changing a copy leaves the original alone:

```aion
a = [1, 2]
b = a
b.append(3)
println("{a} {b}")
```

```output
[1, 2] [1, 2, 3]
```

The same goes for functions. One that changes a list has to return it:

```aion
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

The elements are only copied when a list changes while something else still uses the same one, so passing a long list to a function that reads it costs nothing.

For the same reason, `for` goes through the list as it was at the start, even if the loop changes the variable.

## Lists inside other types

The elements can be of any type, such as structs or other lists. A struct or enum can hold lists of itself, which makes a tree:

```aion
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

## Not there yet

Lists of structs or enums cannot be printed or sorted.
