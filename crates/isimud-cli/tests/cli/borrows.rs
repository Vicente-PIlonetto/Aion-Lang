//! Values that functions and loops use without counting them.

use super::*;

#[test]
fn an_object_stays_while_a_function_uses_it() {
    let program = r#"
class Node {
    name: string;
    next: Node?;
    fn string cut(self, other: Node) {
        // Nothing but this call leads to the other one now.
        self.next = null;
        let filler = Node(name: "filler " + self.name, next: null);
        return other.name + " " + filler.name;
    }
    fn string leave(self, from: Node) {
        from.next = null;
        let filler = Node(name: "filler", next: null);
        return self.name + " " + filler.name;
    }
}
fn Node make(name: string) { return Node(name: name + "!", next: null); }
fn string name_of(node: Node) { return node.name; }
fn main() {
    let first = make("a");
    first.next = make("b");
    if first.next != null { println(first.cut(first.next)); }
    println(first.next == null);
    first.next = make("c");
    if first.next != null { println(first.next.leave(first)); }
    println(name_of(make("temporary")) + name_of(first));
}
"#;
    assert_eq!(
        output_without_leaks("borrows_objects", program),
        "b! filler a!\ntrue\nc! filler\ntemporary!a!\n"
    );
}

#[test]
fn a_loop_goes_through_the_objects_that_a_list_had() {
    let program = r#"
class Item { name: string; }
class Box {
    items: list[Item];
    fn empty(self) { self.items.clear(); }
}
fn string names(items: list[Item]) {
    var all = "";
    for item in items {
        if item.name == "skip" { continue; }
        if item.name == "stop" { break; }
        all += item.name;
    }
    return all;
}
fn Item find(items: list[Item], name: string) {
    for item in items { if item.name == name { return item; } }
    return Item(name: "none");
}
fn main() {
    var box = Box(items: []);
    for name in ["a", "skip", "b", "stop", "c"] { box.items.append(Item(name: name + "")); }
    println(names(box.items));
    let found = find(box.items, "c");
    for item in box.items {
        box.empty();
        let other = Item(name: "other");
        print(item.name + other.name + " ");
    }
    println("{len(box.items)} {found.name} {find([], "x").name}");
    // Kept outside the loop, and changed in it.
    var last = found;
    for item in [Item(name: "1"), Item(name: "2")] { last = item; item.name += "!"; }
    println(last.name);
    for text in ["x", "y"] { let kept = text; print(kept + text); }
    println("");
}
"#;
    assert_eq!(
        output_without_leaks("borrows_loops", program),
        "ab\naother skipother bother stopother cother 0 c none\n2!\nxxyy\n"
    );
}

#[test]
fn loops_can_give_their_variables_the_same_name() {
    let text = r#"levelDefine: high
class Item:
    name: string
fn both(items):
    for item in items: print(item.name)
    for item in items:
        for other in [Item(name: item.name + "1"), item]: print(other.name)
    println("")
both([Item(name: "a"), Item(name: "b")])
for item in [Item(name: "p"), Item(name: "q")]: both([item])
"#;
    let out = with_files("borrows_names", &[("a.imud", text)], &["run", "a.imud"]);
    let expected = "aba1ab1b\npp1p\nqq1q\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn lists_and_strings_are_borrowed_and_changed() {
    let program = r#"
struct Pair { name: string; items: list[int]; }
fn int sum(items: list[int], from: int) {
    if from == len(items) { return 0; }
    return items[from] + sum(items, from + 1);
}
fn list[int] grow(items: list[int]) { var all = items; all.append(len(all)); return all; }
fn fill(items: list[int]) { var own = items; own.append(9); println("{own} {items}"); }
fn string show(pair: Pair) { return "{pair.name} {sum(pair.items, 0)}"; }
fn check(text: string, items: list[int]) throws {
    if len(items) > 2 { throw "too many: " + text; }
}
fn string twice(left: string, right: string) { return left + right + left; }
fn main() {
    var items = [1, 2];
    println(sum(items, 0));
    items = grow(items);
    items = grow(grow(items));
    fill(items);
    println("{items} {sum(grow([5]), 0)}");
    let pair = Pair(name: "p" + "q", items: items);
    println(show(pair) + show(Pair(name: "t", items: [])));
    try { check("x" + "y", [1]); check("z" + pair.name, items); } catch error { println(error); }
    let text = "a" + "b";
    println(twice(text, text) + twice(text + "c", "-"));
}
"#;
    assert_eq!(
        output_without_leaks("borrows_data", program),
        "3\n[1, 2, 2, 3, 4, 9] [1, 2, 2, 3, 4]\n[1, 2, 2, 3, 4] 6\npq 12t 0\ntoo many: zpq\n\
         ababababc-abc\n"
    );
}

#[test]
fn a_function_that_also_runs_in_a_thread_owns_its_values() {
    let program = r#"
fn int count(items: list[string]) { return len(items); }
fn main() throws {
    let items = ["a" + "b", "c"];
    let task = async count(items);
    println("{await task} {count(items)} {count(["d" + items[0]])} {items}");
}
"#;
    assert_eq!(
        output_without_leaks("borrows_threads", program),
        "2 2 1 [\"ab\", \"c\"]\n"
    );
}

#[test]
fn a_loop_keeps_its_list_whatever_happens_to_where_it_was() {
    let program = r#"
class Box { rows: list[list[string]]; }
fn void clear(box: Box) { box.rows.clear(); }
fn string all(box: Box) {
    var text = "";
    for cell in box.rows[0] { clear(box); let other = ["other" + cell]; text += cell; }
    return text + "{len(box.rows)}";
}
fn string first(rows: list[list[string]]) {
    for row in rows { for cell in row { if cell != "" { return cell; } } }
    return "none";
}
fn main() {
    var rows = [["a" + "1", "a2"], ["", "b" + "2"]];
    let box = Box(rows: rows);
    var text = "";
    for cell in rows[0] { rows[0] = [cell + "!"]; text += cell; }
    for cell in rows[1] { rows = [[cell]]; text += cell; }
    for row in rows { for cell in row { text += cell; }; rows.append([text]); }
    println("{text} {rows} {all(box)}");
    println(first([["", ""], ["", "x" + "y"]]) + first([]));
    var names = ["n" + "1", "n2"];
    for name in names { names = [name]; text = name; print(text + names[0]); }
    println("");
}
"#;
    assert_eq!(
        output_without_leaks("borrows_lists", program),
        "a1a2b2b2 [[\"b2\"], [\"a1a2b2b2\"]] a1a20\nxynone\nn1n1n2n2\n"
    );
}

#[test]
fn a_number_in_a_map_changes_with_one_search() {
    let program = r#"levelDefine: high
class Shop:
    sold: map[string, int]

fn count(words: list[string]) -> map[string, int]:
    counts: map[string, int] = {}
    for word in words:
        if word in counts:
            counts[word] += 1
        else:
            counts[word] = 1
    return counts

counts = count(["a" + "b", "c", "ab"])
before = counts
counts["ab"] *= counts["ab"] + len(counts)
println("{before} {counts}")

shop = Shop(sold: {"tea": 3})
name = "te" + "a"
shop.sold[name] -= 1
prices = {1: {"x": 2.5}}
prices[1]["x"] /= 2
println("{shop.sold} {prices}")

fn more() -> int:
    counts["new"] = 7
    return 1

counts["c"] += more()
println(counts)
"#;
    assert_eq!(
        output_without_leaks("borrows_map", program),
        "{\"ab\": 2, \"c\": 1} {\"ab\": 8, \"c\": 1}\n{\"tea\": 2} {1: {\"x\": 1.25}}\n\
         {\"ab\": 8, \"c\": 2, \"new\": 7}\n"
    );
    let missing = format!("{program}counts[\"none\"] += 1\n");
    let out = output_of_program("borrows_map_whole", program);
    let message = "the map does not have this key at t.imud:32:8";
    assert_program_panics("borrows_map_missing", &missing, &out, message);
    let dir = workdir("borrows_map_ir");
    fs::write(dir.join("t.imud"), program).unwrap();
    let ir = stdout(&isimud(&dir, &["build", "t.imud", "--emit-llvm"]));
    let start = ir.find("@\"isimud.count\"(").unwrap();
    let count = &ir[start..start + ir[start..].find("\n}\n").unwrap()];
    // For `in` and for `+=`, and once more to add a key.
    assert_eq!(count.matches("@isimud_rt_map_find(").count(), 2, "{count}");
    assert_eq!(count.matches("@isimud_rt_map_add(").count(), 1, "{count}");
}
