# Examples

Whole programs, from the folder [`examples`](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples) of the repository. Download it, start one with `isimud run examples/high/primes.imud`, and change it to see what happens.

<!-- high -->

## Fibonacci

A sequence, joined into one line of text.

```isimud from=examples/high/fibonacci.imud
```

```output
0 1 1 2 3 5 8 13 21 34
```

## Values of any type

A struct, an enum and functions that take types in brackets.

```isimud from=examples/high/generics.imud
```

```output
Pair(left: 30, right: "age")
ages: 41
prices: 2.5
empty: nothing
```

## Shapes

Classes that extend each other, behind an interface.

```isimud from=examples/high/shapes.imud
```

```output
point of 0.0
wall of 12.0
door of 8.0, open
```

## Containers

Classes that take types and extend another one, and a bound on what those types can do.

```isimud from=examples/high/containers.imud
```

```output
["1.2", "2.0", "1.9"]
["2.0", "1.9", "1.2"]
```

## JSON of any struct

One function writes every struct, as it goes through the [fields](reflection.md). Its table of escapes is found [while compiling](constants.md).

```isimud from=examples/algorithms/json.imud
```

```output
User {"name": "Ana", "age": 31, "scores": [9.5, 8.0], "address": {"street": "Rua \"A\"\n", "number": 12}, "is_admin": true}
```

## Guess the number

A game that reads from the keyboard and survives answers that are no numbers.

```isimud from=examples/high/guess.imud
```

```input
50
abc
25
37
```

```output
I am thinking of a number from 1 to 100.
Your guess: Lower.
Your guess: `abc` is not a number.
Your guess: Higher.
Your guess: Yes! It took 3 guesses.
```

## Things to do

A list of structs that commands change.

```isimud from=examples/high/tasks.imud
```

```input
add buy bread
add call Bia
done 1
done 9
list
quit
```

```output
> > > > Sorry: there is no task 9
> 1. [x] buy bread
2. [ ] call Bia
> 
```

## Count words

A map from each word to how often it is there.

```isimud from=examples/high/word_count.imud
```

```output
the: 4
saw: 2
dog: 2
```

## Bank account

Errors that say why something is refused.

```isimud from=examples/high/bank.imud
```

```output
Took 30, 70 left
Refused 90: Ana has only 70
Refused -5: the amount must be positive
Took 70, 0 left
```

## Bank accounts with classes

An abstract class with a constructor, private fields and a factory, and two kinds of accounts that extend it.

```isimud from=examples/high/bank_accounts.imud
```

```output
Ana: 149.0 ["+200.0", "-51.0"]
Bia: 149.75 ["+200.0", "-50.25"]
Ana has only 149.0
```

## Stock in a database

Structs from the rows of a query, and changes that happen together or not at all.

```isimud from=examples/high/inventory.imud
```

```output
nothing was moved: there is no chair
Running out:
  desk: 1 left, worth 210
  pen: 2 left, worth 2.4
In January:
  lamp: 5
  pen: -8
```

## Report of a stock

What came into a stock and left it in a period, on the terminal and as a CSV file. The variable `STOCK_DB` chooses the database: SQLite, [Firebird](std-db-high.md#firebird), [PostgreSQL](std-db-high.md#postgresql) or [MySQL](std-db-high.md#mysql).

```isimud from=examples/high/stock_report.imud
```

```output
product             before        in       out     after     worth
Coffee, ground          10         5      2.25     12.75    495.98
Rice                  50.5         0       0.3      50.2    323.79
All of it is worth 819.77
```

## Modules of Python

JSON read into structs, and the mean and median of grades, with modules that come with Python. How they work is in [std.python](std-python-high.md).

```isimud from=examples/high/python.imud
```

```output
Ana 7.5 7.5
Bia 9.333333333333334 9.5
{"students": 2, "best": 10.0}
```

## Modules of JavaScript

Money written as people in a country do, the parts of an address, and data made smaller, with what comes with Node. How it works is in [std.javascript](std-javascript-high.md).

```isimud from=examples/high/javascript.imud
```

```output
Coffee $1,234.50
Rice $32.00
isimud.dev 3
5000 true true
```

## A window

A list of things to do, in a window that follows the data of the program. Its test tries it without a window, and this is what `isimud test` prints. How it works is in [std.vytra](std-vytra-high.md).

```isimud from=examples/high/window.imud test
```

```output
main.imud
  ok      test_a_task_is_added_and_finished

1 passed
```

## The sizes of a folder

A window that shows what takes the most room in a folder. A [thread](threads.md) reads the sizes, and the window shows each one as it comes, with a bar and a button to stop.

```isimud from=examples/high/folder_sizes.imud test
```

```output
main.imud
  ok      test_the_largest_comes_first

1 passed
```

## Game of Life

Lists inside a list, and functions that work on them.

```isimud from=examples/high/life.imud
```

```output
Turn 0
. # . . . . 
. . # . . . 
# # # . . . 
. . . . . . 
. . . . . . 
. . . . . . 
Turn 1
. . . . . . 
# . # . . . 
. # # . . . 
. # . . . . 
. . . . . . 
. . . . . . 
Turn 2
. . . . . . 
. . # . . . 
# . # . . . 
. # # . . . 
. . . . . . 
. . . . . . 
```

## Primes

A function called in a loop.

```isimud from=examples/high/primes.imud
```

```output
2
3
5
7
11
13
17
19
23
29
10
```

## Threads

Several threads take work from a channel, and share the best result so far.

```isimud from=examples/high/threads.imud
```

```output
77031 takes 350 steps, the most of 100000 numbers
```

## Grades

Reads numbers until an empty line, and adds their average to a file.

```isimud from=examples/high/input.imud
```

```input
Ana
8
9.5
ten
7

```

```output
Your name: Grades of Ana, one on each line. An empty line ends them.
cannot convert "ten" to `float`
Average: 8.166666666666666
```

## In short: hello

The smallest program.

```isimud from=examples/hello.imud
```

```output
Hello, Isimud!
```

## In short: expressions

Calculations and what comes first in them.

```isimud from=examples/high/expressions.imud
```

```output
7
9
3.5
-4
1
1280
true
false
Olá, {mundo} 🦅
```

## In short: numbers

Sizes of numbers and how they convert.

```isimud from=examples/high/numbers.imud
```

```output
160
97.7
97
```

## In short: strings

Values inside texts.

```isimud from=examples/high/strings.imud
```

```output
Hello, Isimud! 6 * 7 = 42
================
3... 2... 1... go!
```

## In short: functions

Parameters, results and functions that call themselves.

```isimud from=examples/high/functions.imud
```

```output
43
false
```

## In short: lists

Lists, and going through them.

```isimud from=examples/high/lists.imud
```

```output
Ana: 8.25 from [9.0, 7.5]
Bia: 9.0 from [8.0, 10.0]
```

## In short: structs

Values with named parts.

```isimud from=examples/high/structs.imud
```

```output
small: radius 0.5 at (1.0, 2.0)
large: radius 2.0 at (11.0, 2.0)
```

## In short: enums

Values that are one of several things.

```isimud from=examples/high/enums.imud
```

```output
a circle, 3.0 wide
a rectangle of 2.0 by 3.0
nothing
```

## In short: errors

Errors that a program handles.

```isimud from=examples/high/errors.imud
```

```output
10 for 2: 5.0 each
10 for 0: nobody to share with
7 for 2: 3.5 each
7 for 0: nobody to share with
```

The folder also has a program in [several files](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/modules).

<!-- medium -->

## Sort numbers

Insertion sort, written out.

```isimud from=examples/medium/sort.imud
```

```output
[42, 7, 19, 3, 25]
[3, 7, 19, 25, 42]
```

## Calculator

Works out expressions, does `*` before `+`, and says what is wrong with the bad ones.

```isimud from=examples/medium/calculator.imud
```

```output
2 + 3 * 4 = 14.0
10 / 4 - 1 = 1.5
8 / 0: cannot divide by zero
2 +: a number is missing
```

<!-- low -->

## Stack

Memory that grows with `memory.resize`, and `defer` to give it back.

```isimud from=examples/low/stack.imud
```

```output
6 items in room for 12
36 25 16 9 4 1 
```

## Linked list

Structs that lead to each other through pointers.

```isimud from=examples/low/linked_list.imud
```

```output
40 -> 30 -> 20 -> 10 -> null
10 -> 20 -> 30 -> 40 -> null
```

## Checksum

Goes through bytes with a view.

```isimud from=examples/low/checksum.imud
```

```output
300286872
300417945
```

The folder also has [small kernels](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/kernel) that run [without a system](kernels.md).
