# Testing

A test is code that uses a part of your program and says what should come out. You run all of them after each change, and know at once if something that worked is broken.

## Say what must be true

`assert` does nothing if its condition is true, and ends the program with a panic if not. For a comparison, the message has both values:

<!-- high -->

```isimud panic
fn average(numbers):
    return sum(numbers) / len(numbers)

assert(average([2, 4]) == 3)
assert(average([1, 2]) == 2, "two numbers")
```

```output
panic: assertion failed: average([1, 2]) == 2 (1.5 == 2.0): two numbers at main.imud:5:1
```

<!-- medium -->

```isimud panic
levelDefine: medium

fn int half(n: int) {
    return n / 2
}

fn main() {
    assert(half(6) == 3)
    assert(half(9) == 5, "an odd number")
}
```

```output
panic: assertion failed: half(9) == 5 (4 == 5): an odd number at main.imud:9:5
```

<!-- low -->

```isimud panic
levelDefine: low

fn i32 half(n: i32) {
    return n / 2;
}

fn main() {
    assert(half(6) == 3);
    assert(half(9) == 5, "an odd number");
}
```

```output
panic: assertion failed: half(9) == 5 (4 == 5): an odd number at main.imud:9:5
```

<!-- all -->

The text after the condition is optional, and only evaluated if the condition is false. `assert` also works in release builds, so it can guard a program against its own mistakes. For what can go wrong without a mistake, such as a file that is missing, use an [error](errors.md).

## Write a test

A test is a function whose name starts with `test_`. It takes nothing and gives nothing:

<!-- high -->

```isimud test
fn initials(name: string):
    result = ""
    for word in name.split(" "):
        result += word[0].upper()
    return result

fn test_two_names():
    assert(initials("ada lovelace") == "AL")

fn test_one_name():
    assert(initials("ada") == "A")
```

```output
main.imud
  ok      test_two_names
  ok      test_one_name

2 passed
```

<!-- medium -->

```isimud test
levelDefine: medium

fn int days_in(month: int) {
    return match month {
        2 => 28,
        4, 6, 9, 11 => 30,
        else => 31
    }
}

fn test_short_months() {
    assert(days_in(4) == 30)
    assert(days_in(2) < 30)
}

fn test_long_months() {
    assert(days_in(1) == 31)
}
```

```output
main.imud
  ok      test_short_months
  ok      test_long_months

2 passed
```

<!-- low -->

```isimud test
levelDefine: low

fn u32 checksum(data: []u8) {
    var sum: u32 = 0;
    for byte in data { sum = (sum + byte as u32) % 256; }
    return sum;
}

fn test_empty() {
    assert(checksum(b"") == 0);
}

fn test_letters() {
    assert(checksum(b"AB") == 131);
}
```

```output
main.imud
  ok      test_empty
  ok      test_letters

2 passed
```

<!-- all -->

`isimud test` followed by the file runs them, and prints this. `isimud run` ignores tests, so they can stay next to the code. The `main` of the file does not run.

Each test runs in a process of its own. If one fails, the others still run, and variables outside functions start anew for each. What a test prints is only shown if it fails:

<!-- high -->

```isimud failing
fn price(count):
    println("price of {count}")
    return count * 3

fn test_one(): assert(price(1) == 3)

fn test_many(): assert(price(10) == 25, "ten cost less")

fn test_none(): raise "what is the price of nothing?"
```

```output
main.imud
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.imud:
  price of 10
  panic: assertion failed: price(10) == 25 (30 == 25): ten cost less at main.imud:7:17

test_none, in main.imud:
  unhandled error: what is the price of nothing? at main.imud:9:17

1 passed, 2 failed
```

<!-- medium -->

```isimud failing
levelDefine: medium

fn int price(count: int) {
    println("price of {count}")
    return count * 3
}

fn test_one() { assert(price(1) == 3) }

fn test_many() { assert(price(10) == 25, "ten cost less") }

fn test_none() throws { throw "what is the price of nothing?" }
```

```output
main.imud
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.imud:
  price of 10
  panic: assertion failed: price(10) == 25 (30 == 25): ten cost less at main.imud:10:18

test_none, in main.imud:
  unhandled error: what is the price of nothing? at main.imud:12:25

1 passed, 2 failed
```

<!-- low -->

```isimud failing
levelDefine: low

fn i32 price(count: i32) {
    println("price of {count}");
    return count * 3;
}

fn test_one() { assert(price(1) == 3); }

fn test_many() { assert(price(10) == 25, "ten cost less"); }

fn test_none() throws { throw "what is the price of nothing?"; }
```

```output
main.imud
  ok      test_one
  failed  test_many
  failed  test_none

test_many, in main.imud:
  price of 10
  panic: assertion failed: price(10) == 25 (30 == 25): ten cost less at main.imud:10:18

test_none, in main.imud:
  unhandled error: what is the price of nothing? at main.imud:12:25

1 passed, 2 failed
```

<!-- all -->

A test fails if it panics, if it ends with an error that nothing handled, or if it ends the program.

## Tests of a project

In a [project](command-line.md#projects), `isimud test` needs no file. It runs the tests of two places:

| Place | What it is good for |
| --- | --- |
| The source files, in `src` | Small parts, also functions that only their file can use |
| The folder `tests` | What other files see. These files are not part of the program |

The files in `tests` import the modules of the program as `src/main.imud` does. With a module `src/prices.imud`, this could be `tests/prices.imud`:

<!-- high -->

```text
import prices

fn test_total():
    assert(prices.total([2, 3]) == 5)
```

<!-- medium -->

```text
levelDefine: medium

import prices

fn test_total() {
    assert(prices.total(2, 3) == 5)
}
```

<!-- low -->

```text
levelDefine: low

import prices

fn test_total() {
    assert(prices.total(2, 3) == 5);
}
```

<!-- all -->

| Command | What it does |
| --- | --- |
| `isimud test` | Runs all tests of the project |
| `isimud test tests/prices.imud` | Runs those of a file or folder |
| `isimud test --only total` | Runs those with `total` in their name |
| `isimud test --release` | Tests the program as [`--release`](command-line.md#release-builds) builds it |

The command fails if a test does, so it can guard each change in a repository.
