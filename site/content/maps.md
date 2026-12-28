# Maps

A map keeps a value for each key, so that you can find it again:

<!-- high -->

```isimud
ages = {"Ana": 30, "Bia": 25}
ages["Caio"] = 41
println(ages["Ana"])
println(ages)
println(len(ages))
```

```output
30
{"Ana": 30, "Bia": 25, "Caio": 41}
3
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    var ages = {"Ana": 30, "Bia": 25}
    ages["Caio"] = 41
    println(ages["Ana"])
    println(ages)
    println(len(ages))
}
```

```output
30
{"Ana": 30, "Bia": 25, "Caio": 41}
3
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    var ages: map[string, i32] = {"Ana": 30, "Bia": 25}
    ages["Caio"] = 41
    println(ages["Ana"])
    println(ages)
    println(len(ages))
}
```

```output
30
{"Ana": 30, "Bia": 25, "Caio": 41}
3
```

<!-- all -->

Storing a value for a new key adds it. For a key that is already there, the new value replaces the old one. A map remembers the order in which its keys were added.

<!-- medium low -->

The import is there because the keys are [strings](strings.md). A map with other keys does not need it.

<!-- all -->

## Keys that may be missing

Reading a key that the map does not have stops the program:

<!-- high -->

```isimud panic
ages = {"Ana": 30}
println(ages["Bia"])
```

```output
panic: the map does not have this key at main.imud:2:14
```

<!-- medium -->

```isimud panic
levelDefine: medium

fn main() {
    let rooms = {101: 2, 102: 4}
    println(rooms[205])
}
```

```output
panic: the map does not have this key at main.imud:5:19
```

<!-- low -->

```isimud panic
levelDefine: low

fn main() {
    let rooms: map[i32, i32] = {101: 2, 102: 4}
    println(rooms[205])
}
```

```output
panic: the map does not have this key at main.imud:5:19
```

<!-- all -->

Use `get` to give another value for that case, or ask first with `contains`:

<!-- high -->

```isimud
ages = {"Ana": 30}
println(ages.get("Bia", 0))
if not ages.contains("Bia"):
    println("Bia is not there")
```

```output
0
Bia is not there
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let rooms = {101: 2, 102: 4}
    println(rooms.get(205, 0))
    if !rooms.contains(205) {
        println("There is no room 205")
    }
}
```

```output
0
There is no room 205
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let rooms: map[i32, i32] = {101: 2, 102: 4}
    println(rooms.get(205, 0))
    if !rooms.contains(205) {
        println("There is no room 205")
    }
}
```

```output
0
There is no room 205
```

<!-- all -->

`get` makes counting short:

<!-- high -->

```isimud
count = {}
for word in ["tea", "cake", "tea"]:
    count[word] = count.get(word, 0) + 1
println(count)
```

```output
{"tea": 2, "cake": 1}
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    var count: map[string, int] = {}
    for word in ["tea", "cake", "tea"] {
        count[word] = count.get(word, 0) + 1
    }
    println(count)
}
```

```output
{"tea": 2, "cake": 1}
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    var count: map[string, i32] = {}
    for word in ["tea", "cake", "tea"] {
        count[word] = count.get(word, 0) + 1
    }
    println(count)
}
```

```output
{"tea": 2, "cake": 1}
```

<!-- all -->

## Go through a map

`for` gives each key:

<!-- high -->

```isimud
prices = {"tea": 3.5, "cake": 8.0}
for item in prices:
    println("{item} costs {prices[item]}")
```

```output
tea costs 3.5
cake costs 8.0
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    let prices = {"tea": 3.5, "cake": 8.0}
    for item in prices {
        println("{item} costs {prices[item]}")
    }
}
```

```output
tea costs 3.5
cake costs 8.0
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    let prices: map[string, f64] = {"tea": 3.5, "cake": 8.0}
    for item in prices {
        println("{item} costs {prices[item]}")
    }
}
```

```output
tea costs 3.5
cake costs 8.0
```

<!-- all -->

It goes through the keys that the map had at the start, even if the map changes on the way.

## What maps can do

| Call | What it does |
| --- | --- |
| `map.contains(key)` | Tells whether the map has the key |
| `map.get(key, other)` | Gives the value of the key, or `other` if the map does not have it |
| `map.remove(key)` | Removes the key and its value. If the key is not there, the program stops |
| `map.clear()` | Removes everything |
| `map.keys()` | Gives a [list](lists.md) of the keys |
| `map.values()` | Gives a list of the values |
| `len(map)` | Tells how many keys there are |

`==` tells whether two maps have the same keys with the same values, in any order.

## Types

The type of a map names the type of its keys and that of its values. Keys can be integers, `bool`, `string`, or tuples of these, as in `grid[(x, y)]`. Values can have any type, also lists and other maps:

<!-- high -->

```isimud
scores: map[string, list[int]] = {}
scores["Ana"] = [7, 9]
scores["Ana"].append(10)
println(total(scores, "Ana"))

fn total(scores: map[string, list[int]], name: string) -> int:
    sum = 0
    for score in scores[name]: sum += score
    return sum
```

```output
26
```

<!-- medium -->

```isimud
levelDefine: medium

import std.string

fn main() {
    var scores: map[string, list[int]] = {}
    scores["Ana"] = [7, 9]
    scores["Ana"].append(10)
    println(total(scores, "Ana"))
}

fn int total(scores: map[string, list[int]], name: string) {
    var sum = 0
    for score in scores[name] { sum += score }
    return sum
}
```

```output
26
```

<!-- low -->

```isimud
levelDefine: low

import std.string

fn main() {
    var scores: map[string, list[i32]] = {}
    scores["Ana"] = [7, 9]
    scores["Ana"].append(10)
    println(total(scores, "Ana"))
}

fn i32 total(scores: map[string, list[i32]], name: string) {
    var sum: i32 = 0
    for score in scores[name] { sum += score }
    return sum
}
```

```output
26
```

<!-- high -->

An empty map needs its type written, except where a later line such as `count[word] = 1` tells it.

<!-- medium -->

An empty map needs its type written.

<!-- medium low -->

Write a map in parentheses when it comes right after `if`, `while`, `match` or `in`, where a `{` starts the block.

<!-- all -->

## Copies

Like a list, a map is copied when you assign or pass it, so that changing one does not change the other:

<!-- high -->

```isimud
first = {1: "one"}
second = first
second[2] = "two"
println(first)
println(second)
```

```output
{1: "one"}
{1: "one", 2: "two"}
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    let first = {1: 10}
    var second = first
    second[2] = 20
    println(first)
    println(second)
}
```

```output
{1: 10}
{1: 10, 2: 20}
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    let first: map[i32, i32] = {1: 10}
    var second: map[i32, i32] = first
    second[2] = 20
    println(first)
    println(second)
}
```

```output
{1: 10}
{1: 10, 2: 20}
```

<!-- all -->

The copy is made only when one of them changes.
