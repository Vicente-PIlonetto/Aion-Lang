//! `isimud convert`.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::*;

/// Converts a file and returns what it then has. It must print the same as before.
fn converted(test: &str, text: &str, level: &str) -> String {
    let dir = workdir(test);
    let file = dir.join("t.imud");
    fs::write(&file, text).unwrap();
    let before = isimud(&dir, &["run", "t.imud"]);
    assert!(before.status.success(), "{}", stderr(&before));
    let out = isimud(&dir, &["convert", "t.imud", "--to", level]);
    assert!(out.status.success(), "{}", stderr(&out));
    let after = isimud(&dir, &["run", "t.imud"]);
    let text = fs::read_to_string(&file).unwrap();
    assert!(after.status.success(), "{}\n{text}", stderr(&after));
    assert_eq!(stdout(&after), stdout(&before), "{text}");
    text
}

/// Converts a file that has to stay as it is, and returns the reasons.
fn stays(test: &str, text: &str, level: &str) -> String {
    let dir = workdir(test);
    let file = dir.join("t.imud");
    fs::write(&file, text).unwrap();
    let out = isimud(&dir, &["convert", "t.imud", "--to", level]);
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    stderr(&out)
}

const HIGH: &str = "\
# Adds what is even.
fn total(numbers):
    result = 0
    for n in numbers:  # each one
        if n % 2 == 0 and not n > 100:
            result += n
        elif n < 0:
            pass
        else:
            result += 1
    return result

names = ['Ana', \"Bob\"]
for i, name in enumerate(names):
    println(name, i)

println(total([1, 2, 300]))
";

const MEDIUM: &str = "\
levelDefine: medium

import std.string

// Adds what is even.
fn int total(numbers: list[int]) {
    var result = 0
    for n in numbers {  // each one
        if n % 2 == 0 && !(n > 100) {
            result += n
        } else if n < 0 {
        } else {
            result += 1
        }
    }
    return result
}

fn main() {
    let names = [\"Ana\", \"Bob\"]
    for i, name in names {
        println(\"{name} {i}\")
    }

    println(total([1, 2, 300]))
}
";

#[test]
fn a_high_level_file_becomes_a_medium_one() {
    assert_eq!(converted("convert_medium", HIGH, "medium"), MEDIUM);
}

#[test]
fn a_medium_file_becomes_a_low_one() {
    let low = converted("convert_low", MEDIUM, "low");
    let expected = MEDIUM
        .replace("levelDefine: medium", "levelDefine: low")
        .replace("list[int]", "list[i64]")
        .replace("fn int", "fn i64")
        .replace("var result = 0", "var result: i64 = 0")
        .replace("let names =", "let names: list[string] =");
    assert_eq!(low, expected);
}

#[test]
fn a_medium_file_becomes_a_high_one() {
    let high = converted("convert_high", MEDIUM, "high");
    let expected = "\
levelDefine: high

import std.string

# Adds what is even.
fn total(numbers: list[int]) -> int:
    result = 0
    for n in numbers:  # each one
        if n % 2 == 0 and not (n > 100):
            result += n
        elif n < 0:
            pass
        else:
            result += 1
    return result

names = [\"Ana\", \"Bob\"]
for i, name in enumerate(names):
    println(\"{name} {i}\")

println(total([1, 2, 300]))
";
    assert_eq!(high, expected);
}

#[test]
fn a_file_goes_all_the_way_and_back() {
    let low = converted("convert_all_down", HIGH, "low");
    assert!(low.starts_with("levelDefine: low\n"), "{low}");
    let high = converted("convert_all_up", &low, "high");
    assert!(high.starts_with("levelDefine: high\n"), "{high}");
}

#[test]
fn operators_keep_what_they_give() {
    let text = "\
fn half(n):
    return n // 2
fn rest(n, by):
    return n % by
items = [4, 5, 6]
at = -2
println(half(-7), half(7), 7 / 2, 1 / 4 + 1)
println(rest(-7, 3), rest(7, -3), rest(7, 3), -7.5 // 2, -7.5 % 2.0)
println(items[-1], items[at], items[1:], items[:-1], items[-9:9])
println(5 in items, 7 not in items, \"b\" in \"abc\", 0 < at < 9, 2 ** 5)
println('say \"hi\"', \"ab\" * 2, [0] * 3, \"text\"[-1], \"text\"[1:3])
if items and not \"\":
    println(max(items), min(3, 2), sum(items), sorted([3, 1]), round(2.5), abs(-3))
";
    let medium = converted("convert_operators", text, "medium");
    let low = converted("convert_operators_low", &medium, "low");
    let high = converted("convert_operators_high", &low, "high");
    assert!(high.starts_with("levelDefine: high"), "{high}");
}

#[test]
fn variables_are_declared_where_all_can_see_them() {
    let text = "\
total = 0
fn add(n):
    global total
    total += n
fn sign(n):
    if n < 0:
        word = \"minus\"
        n = -n
    else:
        word = \"plus\"
    return word + \" {n}\"
for i in range(3):
    add(i)
    last = i * 2
    println(last)
for i in range(10, 0, -4):
    println(i)
a, b = 1, 2
a, b = b, a
println(sign(-4), sign(2), total, a, b)
";
    let medium = converted("convert_variables", text, "medium");
    assert!(medium.contains("\nvar total = 0\n"), "{medium}");
    assert!(medium.contains("    var word: string\n"), "{medium}");
    assert!(medium.contains("        let last = i * 2\n"), "{medium}");
    let high = converted("convert_variables_high", &medium, "high");
    assert!(high.contains("global total"), "{high}");
}

#[test]
fn what_can_fail_says_so() {
    let text = "\
fn number(text):
    if text == \"\":
        raise \"nothing here\"
    return int(text)
try:
    println(number(\"12\"))
    println(number(\"\"))
except error:
    println(\"no: {error}\")
finally:
    println(\"done\")
";
    let medium = converted("convert_failures", text, "medium");
    assert!(
        medium.contains("fn int number(text: string) throws {"),
        "{medium}"
    );
    converted("convert_failures_low", &medium, "low");
    converted("convert_failures_high", &medium, "high");
}

#[test]
fn a_file_that_cannot_change_stays() {
    let text = "levelDefine: low\nfn main() {\n    var x: i64 = 1\n    let p: *i64 = &x\n    unsafe { *p = 2 }\n    println(x)\n}\n";
    let reasons = stays("convert_pointers", text, "high");
    assert!(reasons.contains("t.imud:4:"), "{reasons}");
    assert!(reasons.contains("t.imud:5:"), "{reasons}");
    assert!(reasons.contains("pointer"), "{reasons}");

    let text = "fn twice(x):\n    return x * 2\nprintln(twice(1), twice(1.5))\n";
    let reasons = stays("convert_versions", text, "medium");
    assert!(reasons.contains("t.imud:1:10"), "{reasons}");

    let reasons = stays("convert_errors", "x = = 1\n", "medium");
    assert!(reasons.contains("error: "), "{reasons}");
}

#[test]
fn a_file_of_that_level_is_left_alone() {
    let dir = workdir("convert_same");
    fs::write(dir.join("t.imud"), "println( 1 )\n").unwrap();
    let out = isimud(&dir, &["convert", "t.imud", "--to", "high"]);
    assert_eq!(stdout(&out), "t.imud is already at the high level\n");
    assert_eq!(out.status.code(), Some(0));
    let text = fs::read_to_string(dir.join("t.imud")).unwrap();
    assert_eq!(text, "println( 1 )\n");
}

#[test]
fn an_editor_gets_the_text() {
    let dir = workdir("convert_stdin");
    fs::write(dir.join("t.imud"), "println(0)\n").unwrap();
    let args = ["convert", "t.imud", "--to", "medium", "--stdin"];
    let out = isimud_with_input(&dir, &args, "println(1)\n");
    let text = "levelDefine: medium\n\nfn main() {\n    println(1)\n}\n";
    assert_eq!(stdout(&out), text, "{}", stderr(&out));
    let text = fs::read_to_string(dir.join("t.imud")).unwrap();
    assert_eq!(text, "println(0)\n");
}

#[test]
fn reserved_words_keep_their_language() {
    let text = "\
import language.portuguese
para i em range(3):
    se i == 1 e nao i == 2:
        println(\"um\")
    senao:
        println(i)
";
    let medium = converted("convert_words", text, "medium");
    assert!(
        medium.contains("se i == 1 && !(i == 2) {") && medium.contains("} senao {"),
        "{medium}"
    );
}

#[test]
fn the_command_says_what_it_needs() {
    let dir = workdir("convert_usage");
    for args in [
        &["convert"][..],
        &["convert", "t.imud"],
        &["convert", "t.imud", "--to", "top"],
        &["convert", "t.imud", "--to"],
        &["convert", "--to", "low"],
    ] {
        let out = isimud(&dir, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
    }
}

/// The examples of a folder.
fn examples(folder: &str) -> Vec<(String, String)> {
    let files = fs::read_dir(repo_root().join("examples").join(folder)).unwrap();
    let files = files.map(|file| file.unwrap().path());
    let files = files.filter(|path| path.extension().is_some_and(|end| end == "isimud"));
    let files = files.map(|path| {
        let name = path.file_stem().unwrap().to_string_lossy();
        // With an import, the name of the folder would have to fit.
        let text = fs::read_to_string(&path).unwrap();
        let lines = text.lines().filter(|line| !line.starts_with("namespace "));
        let text = lines.collect::<Vec<_>>().join("\n") + "\n";
        (format!("{folder}_{name}"), text)
    });
    files.collect()
}

#[test]
fn examples_print_the_same_at_every_level() {
    let folders = ["high", "medium", "low", "algorithms"];
    let jobs: Vec<_> = folders.into_iter().flat_map(examples).collect();
    assert!(jobs.len() > 20);
    let next = AtomicUsize::new(0);
    let converted = AtomicUsize::new(0);
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                while let Some((name, text)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    converted.fetch_add(keeps_what_it_prints(name, text), Ordering::Relaxed);
                }
            });
        }
    });
    assert!(converted.into_inner() > 50);
}

/// Converts a program to each level it can have. Gives how many those are.
fn keeps_what_it_prints(name: &str, text: &str) -> usize {
    let dir = workdir(&format!("convert_{name}"));
    fs::write(dir.join("own.imud"), text).unwrap();
    // A program with a window would wait for a person, so its tests run.
    let has_window = text.contains("import std.vytra");
    let command = if has_window { "test" } else { "run" };
    let own = isimud(&dir, &[command, "own.imud"]);
    if !own.status.success() {
        // It needs something to read, such as an answer.
        return 0;
    }
    let mut count = 0;
    for level in ["high", "medium", "low"] {
        let file = format!("{level}.imud");
        fs::write(dir.join(&file), text).unwrap();
        let out = isimud(&dir, &["convert", &file, "--to", level]);
        let errors = stderr(&out);
        assert!(!errors.contains("was not changed"), "{name}: {errors}");
        if out.status.success() {
            let new = isimud(&dir, &[command, &file]);
            assert_eq!(
                stdout(&own).replace("own.imud", &file),
                stdout(&new),
                "{name} at {level}: {}",
                stderr(&new)
            );
            count += 1;
        }
    }
    count
}

#[test]
fn values_of_python_are_converted() {
    let text = "levelDefine: high
import python.collections
import python.json
import python.math

data = json.loads('[3, 1, 2]')
println(sum(data), max(data), sorted(data), len(data), str(data[0]))
println(data[0:2], data[1:], data[::-1], data[-1], 2 in data, 5 not in data)
println(data[0] // 2, data[0] % 2, data[0] ** 2, 7 / data[2])
for i, x in enumerate(data): println(i, x)
counter = collections.Counter(['a', 'b', 'a'])
for word, count in counter.items(): println(word, count)
counter['a'] += 2
counter['a'] //= 3
println(counter['a'], math.floor(2.5))
for a, b in zip(data, [4, 5, 6]): println(a, b)
last: int = data[2]
if data and not counter['z']: println(last)
";
    let medium = converted("convert_python", text, "medium");
    for expected in [
        "builtins.sum(data)",
        "import python.builtins",
        "data[0..2]",
        "for (a, b) in",
    ] {
        assert!(medium.contains(expected), "{expected}: {medium}");
    }
    let low = converted("convert_python_low", &medium, "low");
    assert!(low.contains("var counter: python.Object ="), "{low}");
    assert!(low.contains("import std.python"), "{low}");
    converted("convert_python_back", &low, "medium");
    converted("convert_python_high", &medium, "high");
}

#[test]
fn values_of_javascript_are_converted() {
    let text = "levelDefine: high
import javascript.JSON
import javascript.Map
import javascript.Math

data = JSON.parse('[3, 1, 2]')
println(sum(data), max(data), max(data[0], 9), sorted(data), len(data), str(data[0]), list(data))
println(data[0:2], data[1:], data[::-1], data[-1], 2 in data, 5 not in data)
println(data[0] // 2, data[0] % 2, data[0] ** 2, 7 / data[2], round(data[0] / 2), round(data[0] / 7, 2))
for i, x in enumerate(data): println(i, x)
ages = JSON.parse('\\{\"ana\": 30}')
for name, age in ages.items(): println(name, age)
ages['ana'] += 2
ages['ana'] //= 3
println(ages['ana'], Math.floor(2.5))
for a, b in zip(data, [4, 5, 6]): println(a, b)
last: int = data[2]
if data and not ages['none']: println(last)
total = data[0]
total //= 2
println(total)
";
    let medium = converted("convert_javascript", text, "medium");
    for expected in [
        "javascript.sum(data)",
        "import std.javascript",
        "javascript.part(data, null, null, -1)",
        "javascript.has(data, 2)",
    ] {
        assert!(medium.contains(expected), "{expected}: {medium}");
    }
    let low = converted("convert_javascript_low", &medium, "low");
    assert!(low.contains("var ages: javascript.Object ="), "{low}");
    converted("convert_javascript_back", &low, "medium");
    converted("convert_javascript_high", &medium, "high");
}

#[test]
fn a_function_without_a_name_keeps_its_assignment() {
    let text = "levelDefine: high

class Box:
    size: int = 2

fn use(f: fn(int)): f(5)

box = Box()
use(fn(x): box.size //= x - 7)
use(fn(x): box.size = x if x > 9 else box.size + x)
println(box.size)
";
    let medium = converted("convert_closure_assign", text, "medium");
    assert!(medium.contains("fn(x) { box.size = "), "{medium}");
    let back = converted("convert_closure_assign_back", &medium, "high");
    assert!(back.contains("fn(x): box.size = "), "{back}");
}

#[test]
fn a_function_without_a_name_keeps_its_append() {
    let text = "levelDefine: high

class Bag:
    things: list[string] = []
    fn append(self, x: string):
        self.things.append(\"own {x}\")
        return len(self.things)

fn use(f: fn(string)): f(\"Ana\")

bag = Bag()
use(fn(x): bag.things.append(x))
count = fn(x: string): bag.append(x)
println(count(\"b\"), bag.things)
";
    let medium = converted("convert_closure_append", text, "medium");
    assert!(
        medium.contains("fn(x) { bag.things.append(x) }"),
        "{medium}"
    );
    let back = converted("convert_closure_append_back", &medium, "high");
    assert!(back.contains("fn(x): bag.things.append(x)"), "{back}");
}
