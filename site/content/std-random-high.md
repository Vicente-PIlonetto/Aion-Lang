# std.random at the high level

Numbers that differ each time, and choices. Import it with `import std.random`. It has the same functions at the [medium](std-random-medium.md) and [low](std-random-low.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `random.between(low, high)` | `int` | A whole number from one limit to the other, both included |
| `random.fraction()` | `float` | A number from 0 up to 1, without it |
| `random.chance(probability)` | `bool` | True as often as the number says, from 0 to 1 |
| `random.choice(items)` | `The type of the elements` | One element of a list |
| `random.shuffled(items)` | `The same type` | A copy of a list in another order |
| `random.sample(items, count)` | `The same type` | So many elements from different places of a list |
| `random.seed(number)` |  | Makes the numbers that follow the same each time |
| `random.token(size)` | `string` | A text that nobody can guess, with two letters or digits for each of its 16 or `size` bytes |

`choice` and `sample` of a list with too few elements, and `token` with a wrong size, can fail, which raises an [error](errors.md).

## Choices

`shuffled` and `sample` leave the list as it was.

```isimud
levelDefine: high

import std.random

dice = random.between(1, 6)
println(dice >= 1 and dice <= 6)
colors = ["red", "green", "blue"]
println(random.choice(colors) in colors)
println(len(random.sample(colors, 2)), colors)
```

```output
true
true
2 ["red", "green", "blue"]
```

## The same numbers again

With a seed, a program gets the same numbers each time and on every system, which helps to find a mistake or to repeat a game:

```isimud
levelDefine: high

import std.random

random.seed(7)
println([random.between(1, 100) for i in range(5)])
```

```output
[95, 75, 39, 65, 65]
```

## Secrets

Whoever sees enough numbers can find the next ones. For a password or a key, use `token`, which takes its bits from the system and ignores the seed.

Each [thread](threads.md) has numbers of its own, so a seed only counts for the thread that sets it.
