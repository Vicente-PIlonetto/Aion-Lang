//! Owners and loans (ADR 0074): what the checker accepts, and how it lowers their uses. Whether they
//! are used at the right moment is for the MIR.

use isimud_ast::Level;
use isimud_sema::Module;
use isimud_sema::hir::{Expr, ExprKind, Program, Stmt};

const START: &str = "levelDefine: low
import std.memory;
struct Node { value: i32, next: own *Node }
struct Pair { left: own []i32, count: i64 }
fn void consume(nums: own []i32) { }
fn void look(nums: ref []i32) { }
fn void change(nums: ref var []i32) { }
fn void see(node: ref *Node) { }
fn void edit(node: ref var *Node) { }
fn void read(x: ref *i32) { }
fn own *Node keep(node: own *Node) { return node; }
";

fn check(text: &str) -> Result<Program, Vec<String>> {
    let sources = [
        ("main", text),
        (
            "std.memory",
            include_str!("../../../library/std/memory.imud"),
        ),
        ("std.string", ""),
    ];
    let modules: Vec<_> = sources
        .iter()
        .map(|(name, text)| {
            let out = isimud_lexer::lex_at(text, Level::Medium);
            assert_eq!(out.diagnostics, []);
            let parse = if *name == "main" {
                isimud_parser::parse
            } else {
                isimud_parser::parse_library
            };
            let program = parse(&out.tokens, out.level).unwrap();
            let imports = if *name == "main" { vec![1, 2] } else { vec![] };
            Module {
                name: name.to_string(),
                program,
                imports,
            }
        })
        .collect();
    isimud_sema::check(&modules).map_err(|errors| {
        let errors = errors.into_iter();
        errors.map(|(_, error)| error.message).collect()
    })
}

fn in_main(body: &str) -> Result<Program, Vec<String>> {
    check(&format!(
        "{START}fn main() {{\n\
         var nums: own []i32 = memory.own::<i32>(4);\n\
         var node: own *Node = memory.new(Node(value: 1, next: null));\n\
         {body}\n}}"
    ))
}

#[track_caller]
fn accepts(body: &str) {
    if let Err(errors) = in_main(body) {
        panic!("{body}: {errors:?}");
    }
}

#[track_caller]
fn refuses(body: &str, message: &str) {
    match in_main(body) {
        Ok(_) => panic!("{body} was accepted"),
        Err(errors) => assert_eq!(errors, [message], "{body}"),
    }
}

/// How many expressions of `main` are like this.
fn count(program: &Program, is_it: &dyn Fn(&Expr) -> bool) -> usize {
    fn in_expr(expr: &Expr, is_it: &dyn Fn(&Expr) -> bool) -> usize {
        let mut found = usize::from(is_it(expr));
        if let ExprKind::Do(statements, _) = &expr.kind {
            found += in_all(statements, is_it);
        }
        let children = expr.children().into_iter();
        found + children.map(|child| in_expr(child, is_it)).sum::<usize>()
    }
    fn in_all(statements: &[Stmt], is_it: &dyn Fn(&Expr) -> bool) -> usize {
        let each = statements.iter().map(|statement| {
            let exprs = statement.exprs().into_iter();
            let blocks = statement.blocks().into_iter();
            exprs.map(|expr| in_expr(expr, is_it)).sum::<usize>()
                + blocks.map(|block| in_all(block, is_it)).sum::<usize>()
        });
        each.sum()
    }
    let main = &program.functions[program.main.unwrap().0];
    in_all(&main.body, is_it)
}

fn takes(body: &str) -> usize {
    let program = in_main(body).unwrap_or_else(|errors| panic!("{body}: {errors:?}"));
    count(&program, &|expr| matches!(expr.kind, ExprKind::Take(_)))
}

#[test]
fn owners_are_used_without_unsafe() {
    for body in [
        "nums[0] = 42;",
        "nums[0] += 1;",
        "let a: i32 = nums[0];",
        "let a: i64 = len(nums);",
        "node.value = 2;",
        "let a: i32 = node.value;",
        "let a: i32 = (*node).value;",
        "let a: bool = node == null;",
        "let a: bool = node.next != null;",
        "node = null;",
        "node.next = memory.new(Node(value: 2, next: null));",
        "node.next.value = 3;",
        "let pair: Pair = Pair(left: memory.own::<i32>(2), count: 2); println(pair.left[0]);",
        "for x in nums { println(x); }",
        "let names: own []own *i32 = memory.own::<own *i32>(3); println(names[0] == null);",
        "memory.free(nums); memory.free(node);",
        "nums = memory.resize(nums, 8);",
    ] {
        accepts(body);
    }
}

#[test]
fn using_an_owner_as_a_value_takes_it() {
    assert_eq!(takes(""), 0);
    assert_eq!(
        takes("let a: i32 = nums[0]; look(nums); see(node.next);"),
        0
    );
    assert_eq!(takes("consume(nums);"), 1);
    assert_eq!(takes("let other: own []i32 = nums;"), 1);
    assert_eq!(takes("node = keep(node);"), 1);
    assert_eq!(takes("let other: own *Node = keep(node);"), 1);
    assert_eq!(
        takes("let pair: Pair = Pair(left: nums, count: 1); let other: Pair = pair;"),
        2
    );
    assert_eq!(
        takes("node.next = memory.new(Node(value: 1, next: null));"),
        0
    );
}

#[test]
fn owners_leave_a_field_only_with_take() {
    let stays = "what a field, an element or a pointer has cannot be moved out of it";
    refuses("let next: own *Node = node.next;", stays);
    refuses("node = node.next;", stays);
    refuses("let whole: Node = *node;", stays);
    refuses(
        "let names: own []own *i32 = memory.own::<own *i32>(3); let a: own *i32 = names[0];",
        stays,
    );
    accepts("let next: own *Node = memory.take(node.next);");
    accepts("node = memory.take(node.next);");
    accepts("let all: own *Node = memory.take(node);");
    accepts(
        "let names: own []own *i32 = memory.own::<own *i32>(3); let a: own *i32 = memory.take(names[0]);",
    );
    refuses(
        "let fixed: own *Node = null; let a: own *Node = memory.take(fixed);",
        "`fixed` is declared with `let` and cannot change",
    );
    refuses(
        "let a: i32 = memory.take(node.value);",
        "`take` moves an owner, found `i32`",
    );
}

#[test]
fn loans_read_and_only_some_change() {
    for body in [
        "look(nums); change(nums); see(node); edit(node); see(null);",
        "let x: ref []i32 = nums; println(x[0] + x[1]); println(len(x));",
        "let x: ref var []i32 = nums; x[0] = 1; look(x); change(x);",
        "var at: ref *Node = node; while at != null { println(at.value); at = at.next; }",
        "let x: ref []i32 = nums[1..3]; look(nums[0..2]); change(nums[0..2]);",
        "var x: i32 = 1; read(&x); let y: ref var *i32 = &x; *y = 2;",
        "var list: [i32; 4] = [0; 4]; look(&list); change(&list);",
        "for x in nums[0..2] { println(x); }",
    ] {
        accepts(body);
    }
    let only = |shown: &str| format!("`{shown}` lends its value only to read it");
    refuses("let x: ref []i32 = nums; x[0] = 1;", &only("ref []i32"));
    refuses("let x: ref []i32 = nums; change(x);", &only("ref []i32"));
    refuses(
        "let x: ref []i32 = nums; change(x[0..1]);",
        &only("ref []i32"),
    );
    refuses("let x: ref *Node = node; x.value = 1;", &only("ref *Node"));
    refuses("let x: ref *Node = node; edit(x.next);", &only("ref *Node"));
    refuses(
        "let x: ref *Node = node; let a: own *Node = memory.take(x.next);",
        &only("ref *Node"),
    );
    refuses(
        "let x: ref *Node = node; let a: *i32 = &x.value;",
        &only("ref *Node"),
    );
}

#[test]
fn what_is_lent_has_to_stay_somewhere() {
    let nowhere = "nothing keeps this owner while it is lent";
    refuses("look(memory.own::<i32>(2));", nowhere);
    refuses("println(memory.own::<i32>(2)[0]);", nowhere);
    refuses("see(keep(node));", nowhere);
    refuses(
        "let p: *i32 = null; read(p);",
        "expected `ref *i32`, found `*i32`",
    );
    refuses(
        "let x: ref []i32 = nums; consume(x);",
        "expected `own []i32`, found `ref []i32`",
    );
}

#[test]
fn loans_stay_in_functions() {
    let wrong = "a loan can only be a parameter or a variable of a function";
    for text in [
        "struct Holder { node: ref *Node }\nfn main() { }",
        "fn ref *Node first(node: ref *Node) { return node; }\nfn main() { }",
        "let kept: ref *Node = null;\nfn main() { }",
        "fn main() { let a: list[ref *Node] = []; }",
        "fn main() { let a: own []ref *i32 = memory.own::<i32>(1); }",
        "fn main() { let a: i64 = memory.size_of::<ref *i32>(); }",
        "fn main() { let f: fn(ref *i32) = null; }",
    ] {
        let errors = check(&format!("{START}{text}")).unwrap_err();
        assert_eq!(errors[0], wrong, "{text}");
    }
}

#[test]
fn owners_are_refused_where_nothing_follows_them() {
    let holds = |what: &str| format!("`{what}` cannot hold an owner");
    refuses("let a: list[own *Node] = [];", &holds("list[own *Node]"));
    refuses("let a: list[Pair] = [];", &holds("list[Pair]"));
    refuses("var a: [own *Node; 2];", &holds("[own *Node; 2]"));
    refuses("var a: (own *Node, i32);", &holds("(own *Node, i32)"));
    for (text, what) in [
        (
            "struct Outer { nodes: [own *Node; 2] }\nfn main() { }",
            "[own *Node; 2]",
        ),
        (
            "struct Outer { pairs: list[Pair] }\nfn main() { }",
            "list[Pair]",
        ),
        ("fn main() { }\nlet kept: own *Node = null;", "kept"),
        (
            "fn main() { }\nenum Tree { Leaf, Branch(node: own *Node) }",
            "Tree",
        ),
    ] {
        let errors = check(&format!("{START}{text}")).unwrap_err();
        assert_eq!(errors[0], holds(what), "{text}");
    }
    let alone = "a function without a name cannot use `nums`";
    refuses("let f: any = fn(x: i32) { return len(nums); };", alone);
    let any = "a function for any type cannot take `own []i32`";
    let text = format!(
        "{START}fn void id[T](a: T) {{ }}\nfn main() {{ let a: own []i32 = memory.own::<i32>(1); id(a); }}"
    );
    assert_eq!(check(&text).unwrap_err(), [any]);
}

#[test]
fn whole_values_with_owners_are_not_compared_or_written() {
    refuses(
        "let a: Pair = Pair(left: nums, count: 1); println(a);",
        "cannot print a value of type `Pair`",
    );
    refuses(
        "let a: Pair = Pair(left: nums, count: 1); println(a == a);",
        "operator `==` cannot be applied to `Pair` and `Pair`",
    );
}

#[test]
fn owners_and_pointers_are_not_the_same() {
    refuses(
        "let p: *Node = node;",
        "expected `*Node`, found `own *Node`",
    );
    refuses(
        "let p: *Node = memory.release(node);",
        "calling `release` needs `unsafe`",
    );
    accepts("unsafe { let p: *Node = memory.release(node); memory.free(p); }");
    accepts("unsafe { let p: *i32 = memory.release(nums); nums = memory.adopt(p, 4); }");
    refuses(
        "let p: *i32 = memory.alloc::<i32>(4); let a: own []i32 = memory.adopt(p, 4);",
        "calling `adopt` needs `unsafe`",
    );
}
