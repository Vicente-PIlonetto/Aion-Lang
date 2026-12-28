//! Threads, tasks and channels.

use super::*;

#[test]
fn async_runs_a_function_in_another_thread() {
    let high = "levelDefine: high
fn add(start: int, end: int) -> int:
    total = 0
    for i = start; i < end; i++: total += i
    return total
a = async add(0, 1000)
b = async add(1000, 2000)
println(await a + await b)
println(await a)
fn hello(name): println(\"hi {name}\")
await async hello('ana')
tasks = [async add(0, n) for n in [1, 10, 100]]
for task in tasks: println(await task)
";
    let medium = "levelDefine: medium
fn int add(start: int, end: int) {
    var total = 0
    for i in start..end { total += i }
    return total
}
fn main() throws {
    let a: Task[int] = async add(0, 1000)
    let b = async add(1000, 2000)
    println(await a + await b)
}
";
    let low = "levelDefine: low
fn i64 add(start: i64, end: i64) {
    var total: i64 = 0;
    for i in start..end { total += i; }
    return total;
}
fn main() throws {
    let a: Task[i64] = async add(0, 1000);
    let b: Task[i64] = async add(1000, 2000);
    println(await a + await b);
}
";
    for (name, text, expected) in [
        ("async_high", high, "1999000\n499500\nhi ana\n0\n45\n4950\n"),
        ("async_medium", medium, "1999000\n"),
        ("async_low", low, "1999000\n"),
    ] {
        let out = with_files(name, &[("t.imud", text)], &["run", "t.imud"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn an_error_in_a_thread_appears_where_it_is_awaited() {
    let text = "levelDefine: high
struct Missing:
    name: string
fn load(name):
    if name == 'x': raise Missing(name: name)
    if name == 'y': raise 'no ' + name
    return name + '!'
task = async load('x')
try: println(await task)
except Missing as error: println('missing ' + error.name)
try: println(await async load('y'))
except error: println(error)
println(await async load('z'))
";
    let out = with_files("async_errors", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(stdout(&out), "missing x\nno y\nz!\n", "{}", stderr(&out));

    // Nothing else would tell that it failed.
    let text = "levelDefine: high
fn fail(): raise 'lost'
async fail()
";
    let out = with_files("async_lost", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(out.status.code(), Some(101));
    assert!(
        stderr(&out).contains("unhandled error: lost"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn threads_get_copies_of_what_they_are_given() {
    let text = "levelDefine: high
class Node:
    value: int
    next: Node?
fn change(node, items, names):
    node.value += 1
    node.next.value += 10
    items.append(4)
    names['b'] = [2]
    return (node, items, names)
first = Node(value: 1, next: null)
first.next = first
items = [1, 2, 3]
names = {'a': [1]}
result = await async change(first, items, names)
println(first.value, items, names)
println(result[0].value, result[0].next.value, result[1], result[2])
";
    let out = with_files("async_copies", &[("t.imud", text)], &["run", "t.imud"]);
    let expected = "1 [1, 2, 3] {\"a\": [1]}\n12 12 [1, 2, 3, 4] {\"a\": [1], \"b\": [2]}\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn async_takes_only_calls_that_a_thread_can_run() {
    for (index, (text, message)) in [
        ("x = 1\ny = async x", "`async` takes a call"),
        ("x = await 5", "`await` takes a task"),
        ("async = 1", "async"),
        (
            "total = 0\nfn add():\n    global total\n    total += 1\nawait async add()",
            "`total`",
        ),
        (
            "class File:\n    id: int\n    fn drop(self): pass\nfn use(it: File): pass\nasync use(File(id: 1))",
            "`drop`",
        ),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("async_wrong_{index}");
        let shown = errors_with_files(&test, &[("t.imud", &text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
    }
}

#[test]
fn threads_share_a_value_that_one_uses_at_a_time() {
    let high = "levelDefine: high
total = Shared(0)
names = Shared(['z'])
fn add(times):
    for i in range(times):
        lock n in total: n += 1
    lock all in names: all.append(str(times))
tasks = [async add(500), async add(600), async add(700)]
for task in tasks: await task
println(total.get(), len(names.get()))
total.set(5)
println(total.get())
fn early(shared):
    lock n in shared:
        n = 8
        if n > 7: return n * 2
    return 0
println(early(total), total.get())
fn wrong(shared):
    lock n in shared:
        n = 9
        raise 'stop'
try: wrong(total)
except error: println(error, total.get())
copy = names.get()
copy.append('mine')
println(len(copy), len(names.get()))
for i in range(3):
    lock n in total:
        if i == 1: continue
        n += 1
println(total.get())
";
    let medium = "levelDefine: medium
fn add(total: Shared[int], times: int) {
    for i in 0..times { lock n in total { n += 1 } }
}
fn main() throws {
    let total = Shared(0)
    let a = async add(total, 1000)
    let b = async add(total, 1000)
    await a
    await b
    println(total.get())
}
";
    let low = "levelDefine: low
fn add(total: Shared[i64], times: i64) {
    for i in 0..times { lock n in total { n += 1; } }
}
fn main() throws {
    let total: Shared[i64] = Shared(0);
    let a: Task[void] = async add(total, 1000);
    let b: Task[void] = async add(total, 1000);
    await a;
    await b;
    println(total.get());
}
";
    for (name, text, expected) in [
        ("shared_high", high, "1800 4\n5\n16 8\nstop 9\n5 4\n11\n"),
        ("shared_medium", medium, "2000\n"),
        ("shared_low", low, "2000\n"),
    ] {
        let out = with_files(name, &[("t.imud", text)], &["run", "t.imud"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn channels_take_values_from_one_thread_to_another() {
    let high = "levelDefine: high
fn produce(numbers, count):
    for i in range(count): numbers.send([i, i * i])
    numbers.close()
numbers = Channel[list[int]](2)
async produce(numbers, 5)
for pair in numbers: print(pair[1], '')
println('')
try: numbers.receive()
except error: println(error)
words = Channel[string]()
words.send('one' + '!')
words.send('two')
println(words.receive(), words.receive())
";
    let low = "levelDefine: low
fn produce(numbers: Channel[i32]) {
    for i in 0 as i32..4 { numbers.send(i); }
    numbers.close();
}
fn main() throws {
    let numbers: Channel[i32] = Channel[i32](1);
    let task: Task[void] = async produce(numbers);
    println(numbers.receive());
    for n in numbers { print(n); }
    println(\"\");
    await task;
}
";
    for (name, text, expected) in [
        (
            "channel_high",
            high,
            "0 1 4 9 16 \nthe channel is closed\none! two\n",
        ),
        ("channel_low", low, "0\n123\n"),
    ] {
        let out = with_files(name, &[("t.imud", text)], &["run", "t.imud"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn a_program_that_can_never_go_on_ends() {
    for (index, (text, message)) in [
        ("c = Channel[int]()\nc.receive()", "deadlock"),
        (
            "c = Channel[int]()\nfn wait(c): c.receive()\nasync wait(c)",
            "deadlock",
        ),
        (
            "s = Shared(1)\nlock n in s: println(s.get())",
            "the `lock` around this already has the value",
        ),
        (
            "c = Channel[int]()\nc.close()\nc.send(1)",
            "cannot send to a closed channel",
        ),
        ("c = Channel[int](0)", "room for at least one value"),
        (
            "class File:\n    id: int\n    fn drop(self): pass\nfn use(it: any): pass\nit: any = File(id: 1)\nasync use(it)",
            "`drop` cannot go to another thread",
        ),
        (
            "fn deep(n) -> int: return deep(n + 1) + 1\nawait async deep(0)",
            "stack overflow",
        ),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}\n");
        let test = format!("threads_stuck_{index}");
        let out = with_files(&test, &[("t.imud", &text)], &["run", "t.imud"]);
        assert_eq!(out.status.code(), Some(101), "{text}\n{}", stderr(&out));
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn threads_leave_nothing_behind() {
    let text = r#"class Node {
        value: int
        next: Node?
    }
    fn Node ring(size: int) {
        let first = Node(value: 0, next: null)
        var last = first
        for i in 1..size {
            let node = Node(value: i, next: first)
            last.next = node
            last = node
        }
        return first
    }
    fn list[string] work(node: Node, names: list[string], ages: map[string, list[int]]) throws {
        var all = names
        all.append("{node.value} {ages["ana"]}")
        if len(names) > 2 { throw "too many {names}" }
        return all
    }
    fn send(nodes: Channel[Node], count: int) {
        for i in 0..count { nodes.send(ring(i + 1)) }
        nodes.close()
    }
    fn main() throws {
        let name = "a" + "{1}"
        let ages = ["ana": [1, 2], name: [3]]
        let task = async work(ring(3), [name, name], ages)
        println(await task)
        println(await task)
        try { println(await async work(ring(1), [name, name, name], ages)) }
        catch error { println(error) }
        async work(ring(2), [name], ages)
        let nodes: Channel[Node] = Channel(3)
        let sender = async send(nodes, 20)
        var total = 0
        for node in nodes { total += node.value + 1 }
        await sender
        nodes.close()
        println(total)
        let left = Channel[any]()
        left.send(ring(4))
        left.send(name)
        let shared = Shared(ring(5))
        lock node in shared { node.next = ring(2) }
        shared.set(shared.get())
        println(shared.get().value)
    }"#;
    let text = text.replace(
        "[\"ana\": [1, 2], name: [3]]",
        "{\"ana\": [1, 2], name: [3]}",
    );
    assert_eq!(
        output_without_leaks("threads_leaks", &text),
        "[\"a1\", \"a1\", \"0 [1, 2]\"]\n[\"a1\", \"a1\", \"0 [1, 2]\"]\n\
         too many [\"a1\", \"a1\", \"a1\"]\n20\n0\n"
    );
}

/// Each thread has numbers of its own, so none waits for another.
#[test]
fn threads_have_their_own_random_numbers() {
    let text = "levelDefine: high
import std.random
fn some(seed):
    if seed > 0: random.seed(seed)
    return [random.between(1, 1000000) for i in range(4)]
a = async some(0)
b = async some(0)
c = async some(3)
d = async some(3)
println(await a != await b, await c == await d)
";
    let out = with_files("random_threads", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(stdout(&out), "true true\n", "{}", stderr(&out));
}

#[test]
fn programs_run_from_many_threads() {
    let dir = workdir("process_threads");
    fs::write(dir.join("helper.imud"), HELPER).unwrap();
    let built = isimud(&dir, &["build", "helper.imud", "-o", "helper.exe"]);
    assert!(built.status.success(), "{}", stderr(&built));
    let text = "import std.process
import std.path
fn ask(helper, n):
    return process.run(helper, ['echo'], str(n)).output.trim()
helper = path.absolute('helper.exe')
tasks = [async ask(helper, n) for n in range(12)]
println([await task for task in tasks] == ['got ' + str(n) + '!' for n in range(12)])
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    assert_eq!(stdout(&out), "true\n", "{}", stderr(&out));
}
