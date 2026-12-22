# Maps

A map keeps a value for each key, so that you can find it again:

```aion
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

Storing a value for a new key adds it. For a key that is already there, the new value replaces the old one. A map remembers the order in which its keys were added.

## Keys that may be missing

Reading a key that the map does not have stops the program:

```aion panic
ages = {"Ana": 30}
println(ages["Bia"])
```

```output
panic: the map does not have this key at main.aion:2:14
```

Use `get` to give another value for that case, or ask first with `contains`:

```aion
ages = {"Ana": 30}
println(ages.get("Bia", 0))
if not ages.contains("Bia"):
    println("Bia is not there")
```

```output
0
Bia is not there
```

`get` makes counting short:

```aion
count = {}
for word in ["tea", "cake", "tea"]:
    count[word] = count.get(word, 0) + 1
println(count)
```

```output
{"tea": 2, "cake": 1}
```

## Go through a map

`for` gives each key:

```aion
prices = {"tea": 3.5, "cake": 8.0}
for item in prices:
    println("{item} costs {prices[item]}")
```

```output
tea costs 3.5
cake costs 8.0
```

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

The type of a map names the type of its keys and that of its values. Keys can be integers, `bool` or `string`. Values can have any type, also lists and other maps:

```aion
levelDefine: medium

import std.string

fn total(scores: map[string, list[int]], name: string) -> int {
    var sum = 0
    for score in scores[name] { sum += score }
    return sum
}

fn main() {
    var scores: map[string, list[int]] = {}
    scores["Ana"] = [7, 9]
    scores["Ana"].append(10)
    println(total(scores, "Ana"))
}
```

```output
26
```

An empty map needs its type written, except in high-level files where a later line such as `count[word] = 1` tells it.

## Copies

Like a list, a map is copied when you assign or pass it, so that changing one does not change the other:

```aion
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

The copy is made only when one of them changes.
