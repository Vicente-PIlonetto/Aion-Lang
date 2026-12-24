//! Maps and their keys.

use super::*;

#[test]
fn maps_work_as_in_python() {
    let text = r#"levelDefine: high
ages = {"ana": 30, "bia": 25, "ana": 31}
println(ages)
saved = ages
ages["caio"] = 7
ages["bia"] += 1
ages.remove("ana")
println("{ages} {saved} {len(ages)}")
println(ages.contains("ana"))
println(ages.get("ana", -1) + ages.get("caio", -1))
for name in ages:
    ages["x" + name] = 0
println(ages.keys())
println(ages.values())
println({1: 2, 3: 4} == {3: 4, 1: 2})
println({1: 2} != {1: 3})
found = {}
for word in ["um", "oi", "um"]: found[word] = found.get(word, 0) + 1
println(found)
println([{true: [1]}, {}])
found.clear()
println(found)
"#;
    let out = with_files("maps", &[("a.aion", text)], &["run", "a.aion"]);
    assert_eq!(
        stdout(&out),
        "{\"ana\": 31, \"bia\": 25}\n\
         {\"bia\": 26, \"caio\": 7} {\"ana\": 31, \"bia\": 25} 2\nfalse\n6\n\
         [\"bia\", \"caio\", \"xbia\", \"xcaio\"]\n[26, 7, 0, 0]\ntrue\ntrue\n\
         {\"um\": 2, \"oi\": 1}\n[{true: [1]}, {}]\n{}\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_missing_key_panics() {
    for line in [
        "println(m[\"b\"])",
        "m.remove(\"b\")",
        "m[\"b\"] += 1",
        "println({\"a\": 1}[\"b\"])",
    ] {
        let text = format!("levelDefine: high\nm = {{\"a\": 1}}\n{line}\n");
        let out = with_files("nokey", &[("a.aion", &text)], &["run", "a.aion"]);
        let at = line.find("\"b\"").unwrap() + 1;
        assert_eq!(
            stderr(&out),
            format!("panic: the map does not have this key at a.aion:3:{at}\n")
        );
        assert_eq!(out.status.code(), Some(101));
    }
}

#[test]
fn maps_are_freed_exactly_once() {
    let text = r#"struct Person { name: string, friends: map[string, list[Person]] }
    enum Tree { Leaf, Node(inner: map[string, Tree]) }
    fn string fail(text: string) throws { throw "no {text}" }
    fn map[string, string] make(i: int) { return {"a{i}": "b{i}", "c": "d{i}"} }
    fn main() {
        for i in 0..3 {
            var all: map[string, map[string, string]] = {"x{i}": make(i)}
            all["y{i}"] = make(i)
            all["x{i}"]["new{i}"] = "value{i}"
            all["x{i}"]["new{i}"] += "!"
            println(make(i)["c"] + all["x{i}"]["new{i}"])
            try { all[fail("1")]["a{i}"] = "z{i}" } catch error { println(error) }
            try { all["x{i}"][fail("2")] = "z{i}" } catch error { println(error) }
            try { all["x{i}"]["k{i}"] = fail("3") } catch error { println(error) }
            try { println(make(i)[fail("4")]) } catch error { println(error) }
            try { println(make(i).get("q{i}", fail("5"))) } catch error { println(error) }
            try { let m = {"k{i}": "v{i}", "l{i}": fail("6")} } catch error { println(error) }
            try { all.remove(fail("7")) } catch error { println(error) }
            try { println(all["x{i}"][fail("8")]) } catch error { println(error) }
            println(make(i).get("c", "e{i}") + make(i).get("no", "e{i}"))
            let copy = all
            all.remove("x{i}")
            println("{len(copy)} {len(all)} {copy == all} {make(i) == make(i)}")
            var ana = Person(name: "Ana{i}", friends: {})
            ana.friends["school{i}"] = [ana, ana]
            ana.friends["school{i}"].append(ana)
            println(len(ana.friends["school{i}"]))
        }
    }"#;
    let mut expected = String::new();
    for i in 0..3 {
        expected += &format!(
            "d{i}value{i}!\nno 1\nno 2\nno 3\nno 4\nno 5\nno 6\nno 7\nno 8\n\
             d{i}e{i}\n2 1 false true\n3\n"
        );
    }
    assert_eq!(output_without_leaks("mapleaks", text), expected);
}

#[test]
fn tuples_can_be_the_keys_of_maps() {
    let program = r#"levelDefine: high
# The keys of a map can be tuples.
grid: map[(int, int), string] = {}
for x in range(30):
    for y in range(30):
        grid[(x, y)] = "{x}-{y}"
println(len(grid), grid[(3, 4)], (30, 0) in grid, grid.get((9, 99), "none"))
grid[(3, 4)] = "changed"
println(grid[(3, 4)], len(grid))
grid.remove((3, 4))
println((3, 4) in grid, grid[(29, 29)], len(grid))

# Texts, sizes that leave gaps, and tuples inside.
mixed: map[(string, bool, int), int] = {}
for i in range(200):
    mixed[("n" + "{i % 20}", i % 2 == 0, i % 5)] = i
println(len(mixed), mixed[("n7", false, 2)])
deep = {((1, "a"), true): [1], ((1, "b"), true): [2, 3]}
deep[((1, "a"), true)].append(9)
println(deep, ((1, "b"), false) in deep)
println(deep == {((1, "b"), true): [2, 3], ((1, "a"), true): [1, 9]})
for key in deep.keys():
    place, flag = key
    println(place, flag)

fn paths(rows: int, columns: int, known: map[(int, int), int]) -> int:
    if rows == 0 or columns == 0: return 1
    if (rows, columns) in known: return known[(rows, columns)]
    return paths(rows - 1, columns, known) + paths(rows, columns - 1, known)
println(paths(6, 6, {(2, 2): 6}))
words = "the cat and the dog and the cat".split(" ")
pairs: map[(string, string), int] = {}
for i in range(len(words) - 1):
    pair = (words[i], words[i + 1])
    pairs[pair] = pairs.get(pair, 0) + 1
println(pairs)
println({(i, i * i): i for i in range(3)})
"#;
    assert_eq!(
        output_without_leaks("tuple_keys", program),
        r#"900 3-4 false none
changed 900
false 29-29 899
20 187
{((1, "a"), true): [1, 9], ((1, "b"), true): [2, 3]} false
true
(1, "a") true
(1, "b") true
924
{("the", "cat"): 2, ("cat", "and"): 1, ("and", "the"): 2, ("the", "dog"): 1, ("dog", "and"): 1}
{(0, 0): 0, (1, 1): 1, (2, 4): 2}
"#
    );
}

#[test]
fn mistakes_with_the_keys_of_maps_are_explained() {
    let text = "levelDefine: high
a = {(1.5, 2): 1}
t: tuple[int, int] = (1, 2)
x = 1
g = {(1, 2): 3}
println(g[x, x])
class Box[T]:
    value: T
b = Box[(int, string)](value: (1, \"a\"))
println(g[(x, x)], b.value)
";
    let errors = errors_with_files("wrong_keys", &[("t.aion", text)], "t.aion");
    for part in [
        "the keys of a map cannot be `(float, int)`",
        "they can be integers, `bool`, `string`, or tuples of these",
        "unknown type `tuple`",
        "the type of a tuple is written `(int, string)`",
        "a key of several parts needs parentheses, as in `m[(a, b)]`",
    ] {
        assert!(errors.contains(part), "{part} is not in {errors}");
    }
    assert_eq!(errors.matches("error:").count(), 3, "{errors}");
}

#[test]
fn texts_of_every_length_are_different_keys() {
    let program = r#"
fn main() {
    // Each text differs from the first of its length in one place.
    var texts: list[string] = [""];
    var base = "";
    for length in 1..=20 {
        base += "a";
        texts.append(base);
        for at in 0..length { texts.append(string.slice(base, 0, at) + "b" + string.slice(base, at + 1, length)); }
    }
    var places: map[string, int] = {};
    for text in texts { assert(!places.contains(text)); places[text] = len(places); }
    assert(len(places) == len(texts));
    for i, text in texts { assert(places[text] == i); assert(places.contains("" + text)); }
    for text in texts { places.remove(text); assert(!places.contains(text)); }
    println(len(places));
}
"#;
    assert_eq!(output_without_leaks("map_text_lengths", program), "0\n");
}

#[test]
fn keys_that_were_missing_can_be_added_to_any_map() {
    let program = r#"
fn main() {
    var first: map[int, int] = {};
    var second: map[int, int] = {};
    for key in 0..500 {
        assert(!first.contains(key));
        // The other map changes between looking for the key and adding it.
        second[key * 7] = key;
        first[key] = key + 1;
        assert(!second.contains(-key - 1));
        first[-key - 1] = key;
        second.remove(key * 7);
        assert(!second.contains(key * 7));
    }
    var sum = 0;
    for key, value in first { assert(first[key] == value); sum += value; }
    println("{len(first)} {len(second)} {sum} {first[0]}");
}
"#;
    assert_eq!(
        output_without_leaks("map_missing_keys", program),
        "1000 0 250000 1\n"
    );
}
