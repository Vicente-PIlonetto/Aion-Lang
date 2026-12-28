# Practice: the basics

Short activities about variables, loops and functions. The first ones ask what a program prints. The others ask you to write one.

Write each program in a file and start it with `isimud run`. Compare what it prints with what is here, and only then look at the solution. There are other good ways to write most of them.

What you finish is kept in this browser.

## Follow a loop

<!-- high -->

```isimud predict
total = 0
for n in 1..5:
    if n % 2 == 0: total += n
    println(total)
```

```output
0
2
2
6
```

<!-- medium -->

```isimud predict
levelDefine: medium

fn main() {
    var total: int = 0
    for n in 1..5 {
        if n % 2 == 0 { total += n }
        println(total)
    }
}
```

```output
0
2
2
6
```

<!-- low -->

```isimud predict
levelDefine: low

fn main() {
    var total: i32 = 0
    for n in 1..5 {
        if n % 2 == 0 { total += n }
        println(total)
    }
}
```

```output
0
2
2
6
```

<!-- all -->

## Divide

<!-- high -->

```isimud predict
println(7 / 2)
println(7 // 2)
println(7 % 2)
```

```output
3.5
3
1
```

<!-- medium -->

```isimud predict
levelDefine: medium

fn main() {
    println(7 / 2)
    println(7.0 / 2.0)
    println(7 % 2)
}
```

```output
3
3.5
1
```

<!-- low -->

```isimud predict
levelDefine: low

fn main() {
    println(7 / 2)
    println(7.0 / 2.0)
    println(7 % 2)
}
```

```output
3
3.5
1
```

<!-- all -->

## Leave a loop

<!-- high -->

```isimud predict
n = 0
loop:
    n += 3
    if n == 6: continue
    if n > 10: break
    println(n)
println("end {n}")
```

```output
3
9
end 12
```

<!-- medium -->

```isimud predict
levelDefine: medium

fn main() {
    var n: int = 0
    loop {
        n += 3
        if n == 6 { continue }
        if n > 10 { break }
        println(n)
    }
    println("end {n}")
}
```

```output
3
9
end 12
```

<!-- low -->

```isimud predict
levelDefine: low

fn main() {
    var n: i32 = 0
    loop {
        n += 3
        if n == 6 { continue }
        if n > 10 { break }
        println(n)
    }
    println("end {n}")
}
```

```output
3
9
end 12
```

<!-- all -->

## Greet someone

Keep a name and an age in variables, and use both in one sentence. Next year has to be calculated.

```hint
A calculation can go inside the `{ }` of a string.
```

<!-- high -->

```isimud solution
name = "Ana"
age = 20
println("Hello, {name}! Next year you will be {age + 1}.")
```

```output
Hello, Ana! Next year you will be 21.
```

<!-- medium -->

```isimud solution
levelDefine: medium

import std.string

fn main() {
    let name: string = "Ana"
    let age: int = 20
    println("Hello, {name}! Next year you will be {age + 1}.")
}
```

```output
Hello, Ana! Next year you will be 21.
```

<!-- low -->

```isimud solution
levelDefine: low

import std.string

fn main() {
    let name: string = "Ana"
    let age: i32 = 20
    println("Hello, {name}! Next year you will be {age + 1}.")
}
```

```output
Hello, Ana! Next year you will be 21.
```

<!-- all -->

## Add the even numbers

Add all even numbers from 1 to 100, with 100 included.

```hint
`1..=100` includes the 100. A number is even if the remainder of dividing it by 2 is 0.
```

<!-- high -->

```isimud solution
total = 0
for n in 1..=100:
    if n % 2 == 0: total += n
println(total)
```

```output
2550
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn main() {
    var total: int = 0
    for n in 1..=100 {
        if n % 2 == 0 { total += n }
    }
    println(total)
}
```

```output
2550
```

<!-- low -->

```isimud solution
levelDefine: low

fn main() {
    var total: i32 = 0
    for n in 1..=100 {
        if n % 2 == 0 { total += n }
    }
    println(total)
}
```

```output
2550
```

<!-- all -->

## FizzBuzz

Count from 1 to 15. Print `Fizz` instead of the multiples of 3, `Buzz` instead of the multiples of 5, and `FizzBuzz` for the multiples of both.

```hint
Test for both first. After an `if` that was true, the ones after it are not tried.
```

<!-- high -->

```isimud solution
for n in 1..=15:
    if n % 15 == 0:
        println("FizzBuzz")
    elif n % 3 == 0:
        println("Fizz")
    elif n % 5 == 0:
        println("Buzz")
    else:
        println(n)
```

```output
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn main() {
    for n in 1..=15 {
        if n % 15 == 0 {
            println("FizzBuzz")
        } else if n % 3 == 0 {
            println("Fizz")
        } else if n % 5 == 0 {
            println("Buzz")
        } else {
            println(n)
        }
    }
}
```

```output
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
```

<!-- low -->

```isimud solution
levelDefine: low

fn main() {
    for n in 1..=15 {
        if n % 15 == 0 {
            println("FizzBuzz")
        } else if n % 3 == 0 {
            println("Fizz")
        } else if n % 5 == 0 {
            println("Buzz")
        } else {
            println(n)
        }
    }
}
```

```output
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
```

<!-- all -->

## Convert temperatures

Write a function that turns degrees Celsius into Fahrenheit: multiply by 1.8 and add 32. Call it for 0, 20 and 100.

```hint
With a parameter of a type with a fraction, `20` works as an argument.
```

<!-- high -->

```isimud solution
fn fahrenheit(celsius: float) -> float:
    return celsius * 1.8 + 32

println(fahrenheit(0))
println(fahrenheit(20))
println(fahrenheit(100))
```

```output
32.0
68.0
212.0
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn main() {
    println(fahrenheit(0))
    println(fahrenheit(20))
    println(fahrenheit(100))
}

fn float fahrenheit(celsius: float) {
    return celsius * 1.8 + 32
}
```

```output
32.0
68.0
212.0
```

<!-- low -->

```isimud solution
levelDefine: low

fn main() {
    println(fahrenheit(0))
    println(fahrenheit(20))
    println(fahrenheit(100))
}

fn f64 fahrenheit(celsius: f64) {
    return celsius * 1.8 + 32
}
```

```output
32.0
68.0
212.0
```

<!-- all -->

## Fibonacci

Each number of this sequence is the sum of the two before it, and it starts with 0 and 1. Print the first ten, one on each line.

```hint
Two variables are enough: the current number and the next one. Keep their sum in a third before you change them.
```

<!-- high -->

```isimud solution
current = 0
next = 1
for _ in 0..10:
    println(current)
    sum = current + next
    current = next
    next = sum
```

```output
0
1
1
2
3
5
8
13
21
34
```

<!-- medium -->

```isimud solution
levelDefine: medium

fn main() {
    var current: int = 0
    var next: int = 1
    for _ in 0..10 {
        println(current)
        let sum: int = current + next
        current = next
        next = sum
    }
}
```

```output
0
1
1
2
3
5
8
13
21
34
```

<!-- low -->

```isimud solution
levelDefine: low

fn main() {
    var current: i32 = 0
    var next: i32 = 1
    for _ in 0..10 {
        println(current)
        let sum: i32 = current + next
        current = next
        next = sum
    }
}
```

```output
0
1
1
2
3
5
8
13
21
34
```

<!-- all -->

When these are easy, go on with [data](practice-data.md).
