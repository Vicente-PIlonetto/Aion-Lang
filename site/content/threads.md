# Threads

A thread runs a part of the program next to the others, on another core of the processor if there is one. Use threads for long calculations, or so that a slow file does not hold up the rest.

## Start and wait

`async` before a call runs it in a new thread, and the program goes on at once. It gives a task. `await` waits for the task and gives the result:

<!-- high -->

```isimud
fn add_up(first: int, last: int) -> int:
    total = 0
    for n in range(first, last + 1): total += n
    return total

low = async add_up(1, 500)
high = async add_up(501, 1000)
println(await low + await high)
```

```output
500500
```

<!-- medium -->

```isimud
levelDefine: medium

fn int add_up(first: int, last: int) {
    var total = 0
    for n in first..last + 1 { total += n }
    return total
}

fn main() throws {
    let low = async add_up(1, 500)
    let high = async add_up(501, 1000)
    println(await low + await high)
}
```

```output
500500
```

<!-- low -->

```isimud
levelDefine: low

fn i64 add_up(first: i64, last: i64) {
    var total: i64 = 0
    for n in first..last + 1 { total += n }
    return total
}

fn main() throws {
    let low: Task[i64] = async add_up(1, 500)
    let high: Task[i64] = async add_up(501, 1000)
    println(await low + await high)
}
```

```output
500500
```

<!-- all -->

- Any function or method of Isimud can run in a thread. It needs no special word where it is declared.
- The arguments are evaluated before the thread starts.
- The type of a task has that of the result in brackets, as in `Task[string]`, or `Task[void]` without a result.
<!-- medium low -->

- Any task can fail, so `await` needs a `try` around it or a function with `throws`.

<!-- all -->

- Awaiting a task again gives its result again.
- The program waits for all its threads before it ends.
- Each task is a thread of the operating system. Dozens or hundreds work well, tens of thousands do not.

To start several, keep the tasks in a list:

<!-- high -->

```isimud
fn count_primes(first, last):
    found = 0
    for n in range(first, last):
        if is_prime(n): found += 1
    return found

fn is_prime(n):
    if n < 2: return false
    for i = 2; i * i <= n; i++:
        if n % i == 0: return false
    return true

tasks = [async count_primes(i * 1000, (i + 1) * 1000) for i in range(4)]
for task in tasks: println(await task)
```

```output
168
135
127
120
```

<!-- medium -->

```isimud
levelDefine: medium

fn bool is_prime(n: int) {
    if n < 2 { return false }
    for i: int = 2; i * i <= n; i++ {
        if n % i == 0 { return false }
    }
    return true
}

fn int count_primes(first: int, last: int) {
    var found = 0
    for n in first..last {
        if is_prime(n) { found += 1 }
    }
    return found
}

fn main() throws {
    var tasks: list[Task[int]] = []
    for i in 0..4 { tasks.append(async count_primes(i * 1000, (i + 1) * 1000)) }
    for task in tasks { println(await task) }
}
```

```output
168
135
127
120
```

<!-- low -->

```isimud
levelDefine: low

fn bool is_prime(n: i32) {
    if n < 2 { return false }
    for i: i32 = 2; i * i <= n; i++ {
        if n % i == 0 { return false }
    }
    return true
}

fn i32 count_primes(first: i32, last: i32) {
    var found: i32 = 0
    for n in first..last {
        if is_prime(n) { found += 1 }
    }
    return found
}

fn main() throws {
    var tasks: list[Task[i32]] = []
    for i in 0 as i32..4 { tasks.append(async count_primes(i * 1000, (i + 1) * 1000)) }
    for task in tasks { println(await task) }
}
```

```output
168
135
127
120
```

<!-- all -->

## Each thread has its own values

What a thread gets is a copy, objects too. A change in one thread is not seen in another, so the result is the way to give something back:

<!-- high -->

```isimud
class Player:
    name: string
    points: int

fn play(player):
    player.points += 10
    return player

ana = Player(name: "Ana", points: 5)
later = await async play(ana)
println(ana.points, later.points)
```

```output
5 15
```

<!-- medium -->

```isimud
levelDefine: medium

class Player {
    number: int
    points: int
}

fn Player play(player: Player) {
    player.points += 10
    return player
}

fn main() throws {
    let ana = Player(number: 7, points: 5)
    let later = await async play(ana)
    println(ana.points)
    println(later.points)
}
```

```output
5
15
```

<!-- low -->

```isimud
levelDefine: low

class Player {
    number: i32
    points: i32
}

fn Player play(player: Player) {
    player.points += 10
    return player
}

fn main() throws {
    let ana: Player = Player(number: 7, points: 5)
    let later: Player = await async play(ana)
    println(ana.points)
    println(later.points)
}
```

```output
5
15
```

<!-- all -->

- Copying a large list takes time, so give a thread only the part that it needs.
- An object with a `drop` cannot go to another thread, since both copies would run it. Make it in the thread that uses it.

<!-- low -->

- A pointer is copied, but not what it leads to. Two threads that use the same memory at once are a mistake that the compiler does not find.

<!-- all -->

The compiler does not let a thread use a variable outside functions that can change:

<!-- high -->

```isimud error
total = 0

fn count():
    global total
    total += 1

await async count()
```

```output
error: this runs in another thread, which cannot use `total`
 --> main.imud:7:7
  |
7 | await async count()
  |       ^^^^^^^^^^^^^
  = help: give `total` to the function as a parameter, or let threads share it with `total = Shared(...)`
```

<!-- medium -->

```isimud error
levelDefine: medium

var total = 0

fn count() { total += 1 }

fn main() throws { await async count() }
```

```output
error: this runs in another thread, which cannot use `total`
 --> main.imud:7:26
  |
7 | fn main() throws { await async count() }
  |                          ^^^^^^^^^^^^^
  = help: give `total` to the function as a parameter, or let threads share it with `total = Shared(...)`
```

<!-- low -->

```isimud error
levelDefine: low

var total: i32 = 0

fn count() { unsafe { total += 1 } }

fn main() throws { await async count() }
```

```output
error: this runs in another thread, which cannot use `total`
 --> main.imud:7:26
  |
7 | fn main() throws { await async count() }
  |                          ^^^^^^^^^^^^^
  = help: give `total` to the function as a parameter, or let threads share it with `total = Shared(...)`
```

<!-- all -->

## Share a value

`Shared(value)` holds a value that several threads can use. `lock` takes it for one block, and other threads that want it wait until the block ends:

<!-- high -->

```isimud
total = Shared(0)

fn count():
    for i in range(1000):
        lock n in total: n += 1

tasks = [async count() for i in range(4)]
for task in tasks: await task
println(total.get())
```

```output
4000
```

<!-- medium -->

```isimud
levelDefine: medium

fn count(total: Shared[int]) {
    for i in 0..1000 {
        lock n in total { n += 1 }
    }
}

fn main() throws {
    let total = Shared(0)
    let first = async count(total)
    let second = async count(total)
    await first
    await second
    println(total.get())
}
```

```output
2000
```

<!-- low -->

```isimud
levelDefine: low

fn count(total: Shared[i32]) {
    for i in 0..1000 {
        lock n in total { n += 1 }
    }
}

fn main() throws {
    let total: Shared[i32] = Shared(0)
    let first: Task[void] = async count(total)
    let second: Task[void] = async count(total)
    await first
    await second
    println(total.get())
}
```

```output
2000
```

<!-- all -->

- `n` is the value itself. What the block changes is there for the next one, also if the block ends with `return` or an error.
- `total.get()` gives a copy, and `total.set(5)` puts another value. Between a `get` and a `set` another thread can change it, so use `lock` for a value that depends on the old one.
- Keep the block short, as the others wait. Using the same value again inside its own `lock` ends the program with a panic.

## Send values

A `Channel` takes values from one thread to another, in the order they were sent. `for` goes through them as they arrive, until the channel is closed:

<!-- high -->

```isimud
fn cook(orders, meals):
    for order in orders: meals.send("{order} is ready")
    meals.close()

orders = Channel[string]()
meals = Channel[string]()
async cook(orders, meals)

for dish in ["soup", "rice", "cake"]: orders.send(dish)
orders.close()
for meal in meals: println(meal)
```

```output
soup is ready
rice is ready
cake is ready
```

<!-- medium -->

```isimud
levelDefine: medium

fn squares(numbers: Channel[int], results: Channel[int]) {
    for n in numbers { results.send(n * n) }
    results.close()
}

fn main() {
    let numbers = Channel[int]()
    let results = Channel[int]()
    async squares(numbers, results)

    for n in 1..4 { numbers.send(n) }
    numbers.close()
    for result in results { println(result) }
}
```

```output
1
4
9
```

<!-- low -->

```isimud
levelDefine: low

fn squares(numbers: Channel[i32], results: Channel[i32]) {
    for n in numbers { results.send(n * n) }
    results.close()
}

fn main() {
    let numbers: Channel[i32] = Channel()
    let results: Channel[i32] = Channel()
    async squares(numbers, results)

    for n in 1 as i32..4 { numbers.send(n) }
    numbers.close()
    for result in results { println(result) }
}
```

```output
1
4
9
```

<!-- all -->

- `receive()` waits for one value. It fails with an error if the channel is closed and has no more.
- `Channel[int](10)` holds up to 10 values, and `send` waits while it is full. Without a number there is no limit.
- Several threads can send and receive on one channel. Each value goes to only one of them.
- Sending to a closed channel is a mistake in the program, so it causes a panic.

## Errors in a thread

An error does not get lost. It appears where the task is awaited:

<!-- high -->

```isimud
fn load(name):
    if name == "": raise "a name is missing"
    return "data of {name}"

for task in [async load("ana"), async load("")]:
    try: println(await task)
    except error: println("Sorry: {error}")
```

```output
data of ana
Sorry: a name is missing
```

<!-- medium -->

```isimud
levelDefine: medium

fn int half(n: int) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}

fn main() {
    let task = async half(7)
    try {
        println(await task)
    } catch error {
        println("Sorry: {error}")
    }
}
```

```output
Sorry: the number is odd
```

<!-- low -->

```isimud
levelDefine: low

fn i32 half(n: i32) throws {
    if n % 2 != 0 { throw "the number is odd" }
    return n / 2
}

fn main() {
    let task: Task[i32] = async half(7)
    try {
        println(await task)
    } catch error {
        println("Sorry: {error}")
    }
}
```

```output
Sorry: the number is odd
```

<!-- all -->

- If nothing awaits a task that failed, the program ends as with any error that nothing handles.
- A panic in a thread ends the whole program.
- If every thread waits for another, none can go on. The program then ends with a panic that says so.
