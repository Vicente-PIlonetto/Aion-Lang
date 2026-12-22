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

Lists cannot be compared, joined with `+`, sorted, searched or cut into parts, and elements cannot be removed. Lists of structs or enums cannot be printed.
