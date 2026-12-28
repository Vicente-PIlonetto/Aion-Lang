//! Behaviour is covered by running real executables in `isimud-cli`. These tests
//! cover only what an executable's output cannot show.

use isimud_diagnostics::SourceFile;

fn generate(text: &str) -> String {
    let source = SourceFile::new("dir/a \"b\".imud", text);
    let lexed = isimud_lexer::lex_at(text, isimud_lexer::Level::Medium);
    let module = isimud_sema::Module {
        name: "main".to_string(),
        program: isimud_parser::parse(&lexed.tokens, lexed.level).unwrap(),
        imports: Vec::new(),
    };
    let program = isimud_sema::check(&[module]).unwrap();
    isimud_codegen::generate(&program, &[source], isimud_codegen::Target::Host, None)
}

#[test]
fn text_is_escaped_so_it_cannot_break_out_of_a_constant() {
    let ir = generate(r#"fn main() { println("é\"\\\n") }"#);
    assert!(ir.contains(r#"[5 x i8] c"\C3\A9\22\5C\0A""#), "{ir}");
}

#[test]
fn user_functions_cannot_collide_with_c_symbols() {
    let ir = generate("fn main() { printf() }\nfn printf() {}\nfn ação() {}");
    assert!(
        ir.contains("define internal void @\"isimud.printf\"()"),
        "{ir}"
    );
    assert!(ir.contains("@\"isimud.a\\C3\\A7\\C3\\A3o\"()"), "{ir}");
}

#[test]
fn output_is_deterministic() {
    let text = "fn main() { println(1 + 2)\n println(\"a\") }";
    assert_eq!(generate(text), generate(text));
}

/// The code of the function with this name, up to its end.
fn body_of<'a>(ir: &'a str, name: &str) -> &'a str {
    let is_it = |text: &&str| {
        let line = text.lines().next().unwrap_or_default();
        line.starts_with("define ") && line.contains(&format!("@\"{name}\"("))
    };
    ir.split("\n\n")
        .chain(ir.split("\n}\n"))
        .map(str::trim_start)
        .find(is_it)
        .expect("it is there")
}

#[test]
fn what_a_function_only_reads_is_not_counted() {
    let ir = generate(
        "class Point { x: int; }
         fn int read(point: Point) { return point.x; }
         fn int total(points: list[Point]) {
             var sum = 0;
             for point in points { sum += read(point); }
             return sum;
         }
         fn main() { let point = Point(x: 3); println(read(point) + total([point])); }",
    );
    for name in ["isimud.read", "isimud.total"] {
        let body = body_of(&ir, name);
        assert!(!body.contains("list_retain"), "{body}");
    }
    assert!(!body_of(&ir, "isimud.read").contains("release"), "{ir}");
}

#[test]
fn a_function_owns_what_it_changes_or_gives_back() {
    let ir = generate(
        "fn list[int] add(items: list[int]) {
             var all = items;
             all.append(1);
             return all;
         }
         fn list[int] same(items: list[int]) { return items; }
         fn main() { println(len(same(add([1])))); }",
    );
    // Taken out of the parameter, so that nothing copies the elements.
    for name in ["isimud.add", "isimud.same"] {
        assert!(!body_of(&ir, name).contains("list_retain"), "{ir}");
    }
}

#[test]
fn parts_of_objects_are_only_counted_if_the_call_can_change_objects() {
    let ir = generate(
        "class Node { left: Node?; right: Node?; }
         fn int count(node: Node?) {
             if node == null { return 0; }
             return 1 + count(node.left) + count(node.right);
         }
         fn void cut(node: Node, other: Node?) { node.left = null; }
         fn void outer(node: Node) { cut(node, node.left); }
         fn void indirect(node: Node, other: Node?) { outer(node); }
         fn void last(node: Node) { indirect(node, node.left); }
         fn main() { let node = Node(left: null, right: null); last(node); println(count(node)); }",
    );
    assert!(
        !body_of(&ir, "isimud.count").contains("list_retain"),
        "{ir}"
    );
    for name in ["isimud.outer", "isimud.last"] {
        assert!(body_of(&ir, name).contains("list_retain"), "{ir}");
    }
}

#[test]
fn a_loop_only_counts_a_list_that_can_change_meanwhile() {
    let ir = generate(
        "class Box { items: list[int]; }
         fn void clear(box: Box) { box.items.clear(); }
         fn int inner(rows: list[list[int]], box: Box) {
             var sum = 0;
             for i in 0..len(rows) { for item in rows[i] { sum += item; } }
             for item in box.items { sum += item; }
             return sum;
         }
         fn int called(box: Box) {
             var sum = 0;
             for item in box.items { clear(box); sum += item; }
             return sum;
         }
         fn int changed() {
             var items = [1, 2];
             var sum = 0;
             for item in items { items.append(item); sum += item; }
             return sum + len(items);
         }
         fn main() { let b = Box(items: [1]); println(inner([[1]], b) + called(b) + changed()); }",
    );
    assert!(
        !body_of(&ir, "isimud.inner").contains("list_retain"),
        "{ir}"
    );
    for name in ["isimud.called", "isimud.changed"] {
        assert!(body_of(&ir, name).contains("list_retain"), "{ir}");
    }
}

#[test]
fn llvm_knows_the_start_of_a_list_from_its_values() {
    let ir = generate(
        "fn list[float] halve(items: list[float]) {
             var all = items;
             for i in 0..len(all) { all[i] = all[i] / 2.0; }
             return all;
         }
         fn main() { println(halve([1.0])); }",
    );
    let body = body_of(&ir, "isimud.halve");
    let tag = |start: &str| {
        let line = body.lines().find(|line| line.contains(start));
        let line = line.unwrap_or_else(|| panic!("no {start}: {body}"));
        line.rsplit_once("!tbaa ").expect("it has a tag").1
    };
    assert_ne!(tag("load i64, ptr %t"), tag("store double"), "{body}");
    assert_eq!(tag("load double"), tag("store double"), "{body}");
    assert!(body.contains("call ptr @isimud.own("), "{body}");
}
