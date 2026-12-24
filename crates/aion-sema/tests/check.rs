use aion_ast::Level;
use aion_diagnostics::Diagnostic;
use aion_sema::Module;
use aion_sema::hir::{Expr, ExprKind, FunctionId, Program, Stmt, Type};

fn check(text: &str) -> Result<Program, Vec<Diagnostic>> {
    check_modules(&[("main", text)])
        .map_err(|errors| errors.into_iter().map(|(_, error)| error).collect())
}

/// Checks a program made of these modules. The first holds `main`. All can use
/// strings, whatever their level.
fn check_modules(modules: &[(&str, &str)]) -> Result<Program, Vec<(usize, Diagnostic)>> {
    let mut modules = parse_modules(modules);
    let library = modules.len();
    for module in &mut modules {
        module.imports.push(library);
    }
    modules.extend(parse_modules(&[("std.string", "")]));
    aion_sema::check(&modules)
}

/// Like `check_modules`, with only the imports that are written.
fn check_exactly(modules: &[(&str, &str)]) -> Result<Program, Vec<(usize, Diagnostic)>> {
    aion_sema::check(&parse_modules(modules))
}

fn parse_modules(modules: &[(&str, &str)]) -> Vec<Module> {
    modules
        .iter()
        .map(|(name, text)| {
            let out = aion_lexer::lex_at(text, Level::Medium);
            assert_eq!(out.diagnostics, []);
            let program = aion_parser::parse(&out.tokens, out.level).unwrap();
            let imports = program
                .imports
                .iter()
                .map(|import| {
                    let path = import.path.to_string();
                    modules.iter().position(|(name, _)| *name == path).unwrap()
                })
                .collect();
            Module {
                name: name.to_string(),
                program,
                imports,
            }
        })
        .collect()
}

/// The statements of the first function, without the marks of where they are from.
fn statements(program: &Program) -> impl Iterator<Item = &Stmt> {
    let all = program.functions[0].body.iter();
    all.filter(|statement| !matches!(statement, Stmt::At(_)))
}

fn first_expr(program: &Program) -> &Expr {
    match statements(program).next() {
        Some(Stmt::Expr(expr)) => expr,
        other => panic!("not an expression: {other:?}"),
    }
}

fn errors(text: &str) -> Vec<String> {
    let errors = check(text).expect_err("expected an error");
    errors.into_iter().map(|d| d.message).collect()
}

fn errors_in_main(body: &str) -> Vec<String> {
    errors(&format!("fn main() {{\n{body}\n}}"))
}

#[test]
fn functions_may_be_called_before_they_are_declared() {
    let program = check("fn main() { later() }\nfn later() {}").unwrap();
    assert_eq!(program.main, Some(FunctionId(0)));
    let call = first_expr(&program);
    assert_eq!(call.kind, ExprKind::Call(FunctionId(1), vec![]));
    assert_eq!(call.ty, Type::Void);
}

#[test]
fn a_program_needs_main() {
    assert_eq!(errors("fn other() {}"), ["program has no `main` function"]);
    assert_eq!(errors(""), ["program has no `main` function"]);
}

#[test]
fn function_names_are_unique_and_cannot_shadow_print() {
    assert_eq!(
        errors("fn main() {}\nfn a() {}\nfn a() {}\nfn print() {}\nfn println() {}"),
        [
            "`a` is already defined",
            "`print` is a built-in function and cannot be redefined",
            "`println` is a built-in function and cannot be redefined"
        ]
    );
}

#[test]
fn unknown_names_are_reported_all_at_once() {
    assert_eq!(
        errors_in_main("prnt(x)\ny"),
        [
            "unknown function `prnt`",
            "unknown name `x`",
            "unknown name `y`"
        ]
    );
}

#[test]
fn naming_a_function_without_calling_it_is_an_error() {
    assert_eq!(errors_in_main("main"), ["function `main` must be called"]);
}

#[test]
fn argument_counts_are_checked() {
    assert_eq!(
        errors_in_main("print()\nprintln(1, 2)\nmain(1)"),
        [
            "`print` takes 1 argument, but 0 were given",
            "`println` takes 1 argument, but 2 were given",
            "`main` takes 0 arguments, but 1 was given",
        ]
    );
}

#[test]
fn print_rejects_void() {
    assert_eq!(
        errors_in_main("println(main())"),
        ["cannot print a value of type `void`"]
    );
}

#[test]
fn operators_check_their_operands() {
    assert_eq!(
        errors_in_main("1 + true\n!1\n-\"a\"\n1 && true\n1 == true\ntrue < false"),
        [
            "operator `+` cannot be applied to `int` and `bool`",
            "operator `!` cannot be applied to `int`",
            "operator `-` cannot be applied to `string`",
            "operator `&&` cannot be applied to `int` and `bool`",
            "operator `==` cannot be applied to `int` and `bool`",
            "operator `<` cannot be applied to `bool` and `bool`",
        ]
    );
}

#[test]
fn one_mistake_gives_one_error() {
    assert_eq!(
        errors_in_main("println(-(1 + x) * 2)"),
        ["unknown name `x`"]
    );
}

#[test]
fn integer_literals_must_fit() {
    let program = check("fn main() { -9223372036854775808 }").unwrap();
    assert_eq!(first_expr(&program).kind, ExprKind::Int(i64::MIN.into()));
    let too_large = ["integer literal does not fit in `int`"];
    assert_eq!(errors_in_main("9223372036854775808"), too_large);
    assert_eq!(errors_in_main("-9223372036854775809"), too_large);
    let limits = "fn main() { u128(340282366920938463463374607431768211455)
        i128(-170141183460469231731687303715884105728)
        9223372036854775808 + i128(1) }";
    assert!(check(limits).is_ok());
    let above = "i128(170141183460469231731687303715884105728)\nu128(-1)";
    assert_eq!(
        errors_in_main(above),
        [
            "integer literal does not fit in `i128`",
            "integer literal does not fit in `u128`",
        ]
    );
}

#[test]
fn literals_become_f32() {
    let program = check("fn main() { let x: f32 = 0.1; x * 2 }").unwrap();
    let expected = ExprKind::Float(f64::from(0.1f32));
    let is_rounded = program.functions[0]
        .body
        .iter()
        .any(|stmt| matches!(stmt, Stmt::Store { value, .. } if value.kind == expected));
    assert!(is_rounded, "{:?}", program.functions[0].body);
    assert_eq!(
        errors_in_main("let x: f32 = 1e39\nlet y: f32 = 16777217\nf32(1) + float(1)"),
        [
            "floating-point literal does not fit in `f32`",
            "integer literal has no exact `f32` value",
            "operator `+` cannot be applied to `f32` and `float`",
        ]
    );
}

#[test]
fn variables_and_functions_type_check() {
    let program = "fn main() {
        let a = 1
        var b: string = \"x\"
        b = \"y\"
        let c = twice(a) == 2 && same(true)
        println(c)
    }
    fn int twice(n: int) { return n * 2 }
    fn bool same(b: bool) { return b }
    fn void nothing() { return }";
    assert!(check(program).is_ok());
}

#[test]
fn assignment_follows_let_var_and_parameter_rules() {
    assert_eq!(
        errors_in_main("let a = 1\na = 2\nvar b = 1\nb = true\nc = 1"),
        [
            "`a` is declared with `let` and cannot change",
            "expected `int`, found `bool`",
            "unknown name `c`",
        ]
    );
    assert_eq!(
        errors("fn main() {}\nfn f(p: int) { p = 1 }"),
        ["parameter `p` cannot change"]
    );
}

#[test]
fn a_name_is_declared_once_per_function() {
    assert_eq!(
        errors("fn main() { let a = 1; let a = 2 }\nfn f(p: int, p: int) { var p = 1 }"),
        [
            "`a` is already declared",
            "`p` is already declared",
            "`p` is already declared",
        ]
    );
}

#[test]
fn a_variable_exists_only_after_its_declaration() {
    assert_eq!(
        errors_in_main("println(a)\nlet a = a"),
        ["unknown name `a`", "unknown name `a`"]
    );
}

#[test]
fn variables_do_not_leak_between_functions() {
    assert_eq!(
        errors("fn main() { let a = 1 }\nfn f() { println(a) }"),
        ["unknown name `a`"]
    );
}

#[test]
fn a_variable_hides_a_function_of_the_same_name() {
    assert_eq!(
        errors("fn main() { let f = 1; println(f); f() }\nfn f() {}"),
        ["`f` is a variable, not a function"]
    );
}

#[test]
fn types_must_match_everywhere() {
    assert_eq!(
        errors(
            "fn main() {
                let a: int = \"x\"
                f(true, 1)
            }
            fn string f(a: int, b: bool) { return a }"
        ),
        [
            "expected `int`, found `string`",
            "expected `int`, found `bool`",
            "expected `bool`, found `int`",
            "expected `string`, found `int`",
        ]
    );
}

#[test]
fn type_names_are_checked_once() {
    assert_eq!(
        errors(
            "fn main() { let a: real = 1; println(a); println(f(1)) }
            fn bar f(p: foo) { return p }"
        ),
        [
            "unknown type `foo`",
            "unknown type `bar`",
            "unknown type `real`"
        ]
    );
}

#[test]
fn void_is_only_a_result_type() {
    assert_eq!(
        errors("fn main() { let a = main() }\nfn f(p: void) {}"),
        [
            "`void` can only be used as a result type",
            "cannot store a value of type `void`",
        ]
    );
}

#[test]
fn returns_match_the_signature() {
    assert_eq!(
        errors(
            "fn main() { return 1 }
            fn int a() {}
            fn int b() { return }
            fn int c() { return 1; println(2) }"
        ),
        [
            "function `main` does not return a value",
            "function `a` can end without returning `int`",
            "expected a value of type `int`",
        ]
    );
}

#[test]
fn main_has_a_fixed_signature() {
    let message = ["`main` cannot take parameters or return a value"];
    assert_eq!(errors("fn main(a: int) {}"), message);
    assert_eq!(errors("fn int main() { return 1 }"), message);
}

#[test]
fn a_broken_variable_causes_no_further_errors() {
    assert_eq!(
        errors_in_main("var a = x\nprintln(a + 1)\na = true"),
        ["unknown name `x`"]
    );
}

#[test]
fn functions_cannot_be_assigned_to() {
    assert_eq!(
        errors_in_main("main = 1\nprint = 1"),
        [
            "function `main` cannot be assigned to",
            "function `print` cannot be assigned to",
        ]
    );
}

#[test]
fn main_may_spell_out_its_void_result() {
    assert!(check("fn void main() {}").is_ok());
}

#[test]
fn conditions_must_be_bool() {
    assert_eq!(
        errors_in_main("if 1 {}\nif true {} else if \"a\" {}\nwhile main() {}"),
        [
            "expected `bool`, found `int`",
            "expected `bool`, found `string`",
            "expected `bool`, found `void`",
        ]
    );
}

#[test]
fn a_block_keeps_its_variables_to_itself() {
    assert_eq!(
        errors_in_main("if true { let a = 1 }\nprintln(a)"),
        ["unknown name `a`"]
    );
    assert!(
        check("fn main() { if true { let a = 1 } else { let a = true }\nlet a = \"x\" }").is_ok()
    );
}

#[test]
fn a_block_cannot_reuse_a_visible_name() {
    assert_eq!(
        errors(
            "fn main() { let a = 1; loop { let a = 2 } }\nfn f(p: int) { if true { var p = 1 } }"
        ),
        ["`a` is already declared", "`p` is already declared"]
    );
}

#[test]
fn break_and_continue_need_a_loop() {
    assert_eq!(
        errors_in_main("break\nif true { continue }\nwhile true { if true { break } }"),
        ["`break` outside of a loop", "`continue` outside of a loop"]
    );
}

#[test]
fn every_path_must_return() {
    let ok = "fn main() {}
        fn int a(b: bool) { if b { return 1 } else if !b { return 2 } else { return 3 } }
        fn int c() { loop { if true { return 1 } } }
        fn int d() { loop { while true { break }; return 1 } }
        fn int e(b: bool) { while true { if b { return 1 } } }";
    assert!(check(ok).is_ok(), "{:?}", check(ok));
    assert_eq!(
        errors(
            "fn main() {}
            fn int no_else(b: bool) { if b { return 1 } }
            fn int one_path(b: bool) { if b { return 1 } else { println(1) } }
            fn int may_skip(b: bool) { while b { return 1 } }
            fn int breaks() { loop { break } }
            fn int leaves() { while true { break } }"
        ),
        [
            "function `no_else` can end without returning `int`",
            "function `one_path` can end without returning `int`",
            "function `may_skip` can end without returning `int`",
            "function `breaks` can end without returning `int`",
            "function `leaves` can end without returning `int`",
        ]
    );
}

#[test]
fn only_a_reachable_break_ends_a_loop() {
    let ok = "fn main() {}
        fn int a() { loop { continue; break } }
        fn int b() { loop { return 1; if true { break } } }";
    assert!(check(ok).is_ok(), "{:?}", check(ok));
    assert_eq!(
        errors("fn main() {}\nfn int a() { loop { if true { break }; return 1 } }"),
        ["function `a` can end without returning `int`"]
    );
}

#[test]
fn compound_assignment_follows_both_operator_and_assignment_rules() {
    assert_eq!(
        errors_in_main(
            "let a = 1\na += 1\nvar b = 1\nb -= true\nc *= 2\nvar s = \"x\"\ns -= \"y\""
        ),
        [
            "`a` is declared with `let` and cannot change",
            "operator `-` cannot be applied to `int` and `bool`",
            "unknown name `c`",
            "operator `-` cannot be applied to `string` and `string`",
        ]
    );
}

#[test]
fn for_loops_check_their_range_and_variable() {
    assert_eq!(
        errors_in_main(
            "for i in 0..true {}
            for i in \"a\"..=x { println(i) }
            for i in 0..3 { i = 1 }
            println(i)
            for j in j..3 {}
            let k = 1
            for k in 0..3 {}
            for m in 0..3 { let m = 1 }"
        ),
        [
            "expected `int`, found `bool`",
            "unknown name `x`",
            "expected an integer, found `string`",
            "loop variable `i` cannot change",
            "unknown name `i`",
            "unknown name `j`",
            "`k` is already declared",
            "`m` is already declared",
        ]
    );
}

#[test]
fn a_for_loop_may_run_zero_times() {
    assert_eq!(
        errors("fn main() {}\nfn int a() { for i in 0..3 { return i } }"),
        ["function `a` can end without returning `int`"]
    );
}

#[test]
fn literals_take_the_type_that_is_expected() {
    let program = "fn main() {
        let a: u8 = 200
        var b: i16 = -32768
        b = 7
        b += 1
        let c = 1 + a * 2
        let d: u8 = c
        let e: float = 1
        let f = 2 * e - 0.5
        let g: f64 = f
        let h: u64 = 18446744073709551615
        let i: uint = h
        let j: i64 = 1
        let k: int = j
        let l: bool = 3 < a
        let m: float = 1 + 2.5
        let n: i8 = -(-(127 - 1))
        take(1, 2)
        for o in 0..a { let p: u8 = o }
    }
    fn u16 take(a: i32, b: float) { return 9 }";
    assert!(check(program).is_ok(), "{:?}", check(program));
}

#[test]
fn literals_that_do_not_fit_are_rejected() {
    assert_eq!(
        errors_in_main(
            "let a: u8 = 256\nlet b: i8 = -129\nlet c: u32 = -1\nlet d: i8 = 100\nprintln(d + 200)
            println(18446744073709551615)\nlet e: float = 9007199254740993\nprintln(u8(300))"
        ),
        [
            "integer literal does not fit in `u8`",
            "integer literal does not fit in `i8`",
            "integer literal does not fit in `u32`",
            "integer literal does not fit in `i8`",
            "integer literal does not fit in `int`",
            "integer literal has no exact `float` value",
            "integer literal does not fit in `u8`",
        ]
    );
}

#[test]
fn numeric_types_never_mix() {
    let diagnostics = check(
        "fn main() {
            let a: i32 = 1
            let b = 2
            let c = 1.5
            println(a + b)
            println(c * b)
            println(a == b)
            let d: int = a
            let e: int = c
            let f: u8 = 1.0
            for i in a..b {}
            for i in 0..c {}
        }",
    )
    .unwrap_err();
    let messages: Vec<_> = diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "operator `+` cannot be applied to `i32` and `int`",
            "operator `*` cannot be applied to `float` and `int`",
            "operator `==` cannot be applied to `i32` and `int`",
            "expected `int`, found `i32`",
            "expected `int`, found `float`",
            "expected `u8`, found `float`",
            "expected `i32`, found `int`",
            "expected an integer, found `float`",
        ]
    );
    assert!(diagnostics.iter().all(|d| d.help.is_some()));
}

#[test]
fn conversions_need_one_number() {
    assert_eq!(
        errors_in_main(
            "println(int(true))\nprintln(u8())\nprintln(float([1]))\nprintln(bool(1))\nprintln(int)"
        ),
        [
            "cannot convert `bool` to `int`",
            "`u8` takes 1 argument, but 0 were given",
            "cannot convert `list[int]` to `float`",
            "cannot convert to `bool`",
            "type `int` is not a value",
        ]
    );
}

#[test]
fn unsigned_values_cannot_be_negated() {
    assert_eq!(
        errors_in_main("let a: u8 = 1\nprintln(-a)"),
        ["operator `-` cannot be applied to `u8`"]
    );
}

#[test]
fn type_names_cannot_be_reused() {
    assert_eq!(
        errors("fn main() { let float = 1 }\nfn int() {}\nfn f(u8: int) {}"),
        [
            "`int` is a built-in type and cannot be redefined",
            "`float` is a built-in type and cannot be redefined",
            "`u8` is a built-in type and cannot be redefined",
        ]
    );
}

#[test]
fn strings_join_compare_and_convert() {
    let program = "fn main() {
        var s = \"a\" + \"b\"
        s += \"{1}{true}{2.5}{s}\"
        let same: bool = s == \"x\" || s != string(3) + string(false) + string(s)
        let t: string = \"{\"{same}\"}\"
    }";
    assert!(check(program).is_ok(), "{:?}", check(program));
}

#[test]
fn strings_never_mix_with_other_types() {
    let diagnostics = check(
        "fn main() {
            println(\"a\" + 1)
            println(true + \"a\")
            println(\"a\" == 1)
            println(\"a\" - \"b\")
            var s = \"a\"
            s += 1
            let t: string = 1
            println(\"{main()} {nothing}\")
            println(string(main()))
        }",
    )
    .unwrap_err();
    let messages: Vec<_> = diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "operator `+` cannot be applied to `string` and `int`",
            "operator `+` cannot be applied to `bool` and `string`",
            "operator `==` cannot be applied to `string` and `int`",
            "operator `-` cannot be applied to `string` and `string`",
            "operator `+` cannot be applied to `string` and `int`",
            "expected `string`, found `int`",
            "cannot convert `void` to `string`",
            "unknown name `nothing`",
            "cannot convert `void` to `string`",
        ]
    );
    let helped: Vec<_> = diagnostics.iter().map(|d| d.help.is_some()).collect();
    assert_eq!(
        helped,
        [true, true, false, false, true, true, false, false, false]
    );
}

#[test]
fn a_module_and_a_function_can_share_a_name() {
    let program = check_modules(&[
        (
            "main",
            "import f\nimport f.{f}\nfn main() { f(); f.g(); f.f() }",
        ),
        ("f", "public fn f() {}\npublic fn g() {}"),
    ])
    .unwrap();
    let calls: Vec<_> = statements(&program)
        .map(|statement| match statement {
            Stmt::Expr(Expr {
                kind: ExprKind::Call(id, _),
                ..
            }) => id.0,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(calls, [1, 2, 1]);
}

#[test]
fn imports_are_checked() {
    let errors = check_modules(&[
        (
            "main",
            "import a.math
            import b.math
            import a.math.{open, closed, none, open}
            import b.math.{twice}
            fn twice() {}
            fn main() {
                math.open(true)
                math.closed()
                math.none()
                text.open()
                open(1)
                let math = 1
                math.open(1)
                closed()
                math.println(1)
            }",
        ),
        (
            "a.math",
            "public fn open(n: int) {}
            fn closed() { twice(); main.main() }",
        ),
        ("b.math", "public fn twice() {}"),
    ])
    .unwrap_err();
    let messages: Vec<_> = errors
        .iter()
        .map(|(module, error)| (*module, error.message.as_str()))
        .collect();
    assert_eq!(
        messages,
        [
            (0, "a module named `math` is already imported"),
            (0, "`closed` of module `a.math` is not public"),
            (0, "module `a.math` has no `none`"),
            (0, "`open` is already defined or imported"),
            (0, "`twice` is already defined or imported"),
            (0, "expected `int`, found `bool`"),
            (0, "`closed` of module `a.math` is not public"),
            (0, "module `a.math` has no `none`"),
            (0, "unknown module `text`"),
            (0, "`math` is a variable, not a module"),
            (0, "unknown function `closed`"),
            (0, "`math` is a variable, not a module"),
            (1, "unknown function `twice`"),
            (1, "unknown module `main`"),
        ]
    );
}

#[test]
fn struct_declarations_are_checked() {
    assert_eq!(
        errors(
            "fn main() {}
            struct Empty {}
            struct Twice { a: int, a: int }
            struct Bad { a: Missing, b: void, c: main }
            struct int { a: bool }
            struct print { a: bool }
            fn Twice() {}
            struct Itself { a: Itself }
            struct A { b: B }
            struct B { n: int, a: A }"
        ),
        [
            "`int` is a built-in type and cannot be redefined",
            "`print` is a built-in function and cannot be redefined",
            "`Twice` is already defined",
            "a struct needs at least one field",
            "field `a` is already declared",
            "unknown type `Missing`",
            "`void` can only be used as a result type",
            "`main` is a function, not a type",
            "struct `Itself` contains itself",
            "struct `A` contains itself",
        ]
    );
}

#[test]
fn structs_that_grow_too_large_are_rejected() {
    let mut text = "fn main() {}\nstruct S0 { a: int }\n".to_string();
    for i in 1..200 {
        let inner = i - 1;
        text += &format!("struct S{i} {{ a: S{inner}, b: S{inner} }}\n");
    }
    assert!(errors(&text)[0].ends_with("is too large"));
    // The deepest struct comes first, so checking it visits all the others.
    let chain: Vec<_> = (0..50_000)
        .map(|i| format!("struct C{i} {{ a: C{} }}\n", i + 1))
        .collect();
    let text = format!(
        "fn main() {{}}\n{}struct C50000 {{ a: int }}",
        chain.concat()
    );
    assert!(errors(&text)[0].ends_with("is too large"));
    // The chain ends past the depth limit in a struct with more fields.
    let chain: Vec<_> = (0..1000)
        .map(|i| format!("struct C{i} {{ a: C{} }}\n", i + 1))
        .collect();
    let end = "struct C1000 { a: C1001, b: int }\nstruct C1001 { a: int }";
    let text = format!("fn main() {{}}\n{}{end}", chain.concat());
    assert!(errors(&text)[0].ends_with("is too large"));
}

#[test]
fn public_items_cannot_use_private_structs() {
    assert_eq!(
        errors(
            "fn main() {}
            struct Hidden { public a: int }
            public struct Shown { public h: Hidden, h2: Hidden }
            public fn Hidden f(a: int, b: Hidden) { return b }
            public fn Shown g(s: Shown) { return s }
            fn Hidden own(h: Hidden) { return h }"
        ),
        [
            "`Hidden` is not public, but this field is",
            "`Hidden` is not public, but function `f` is",
            "`Hidden` is not public, but function `f` is",
        ]
    );
}

#[test]
fn struct_values_are_checked() {
    let diagnostics = check(
        "struct P { x: int, y: u8 }
        struct Q { p: P }
        fn f(n: int) {}
        fn main() {
            let p = P(x: 1, y: 300)
            P(x: 1)
            P(x: true, z: 1, y: 1, x: 2)
            P(1, 2)
            f(n: 1)
            var q = Q(p: P(x: 1, y: 2))
            q.p.z = 1
            q.p.y = 256
            q.p.x += true
            q.p = q
            let r = q
            r.p.x = 1
            println(q == q)
            println(q.p.x.y)
            println(P)
            P = 1
            let n: P = 1
            let s: string = q
            println(\"\" + q)
            f = 1
        }",
    )
    .unwrap_err();
    let messages: Vec<_> = diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "integer literal does not fit in `u8`",
            "field `y` of `P` has no value",
            "expected `int`, found `bool`",
            "struct `P` has no field `z`",
            "field `x` is given twice",
            "the fields of `P` must be given by name",
            "struct `P` has no field `z`",
            "integer literal does not fit in `u8`",
            "operator `+` cannot be applied to `int` and `bool`",
            "expected `P`, found `Q`",
            "`r` is declared with `let` and cannot change",
            "`int` has no fields",
            "type `P` is not a value",
            "type `P` cannot be assigned to",
            "expected `P`, found `int`",
            "expected `string`, found `Q`",
            "operator `+` cannot be applied to `string` and `Q`",
            "function `f` cannot be assigned to",
        ]
    );
}

#[test]
fn other_modules_see_only_public_structs_and_fields() {
    let errors = check_modules(&[
        (
            "main",
            "import m
            import m.{Hidden}
            struct Open { a: int }
            fn main() {
                let h: m.Hidden = m.open()
                let o = m.open()
                println(o.shown + o.secret)
                let p = m.Open(shown: 1, secret: 2)
                let q: Open = o
                println(m.shown)
                let r: n.Open = o
            }",
        ),
        (
            "m",
            "struct Hidden { public a: int }
            public struct Open { public shown: int, secret: int }
            public fn Open open() { return Open(shown: 1, secret: 2) }",
        ),
    ])
    .unwrap_err();
    let messages: Vec<_> = errors.iter().map(|(_, e)| e.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "`Hidden` of module `m` is not public",
            "`Hidden` of module `m` is not public",
            "field `secret` of `m.Open` is not public",
            "field `secret` of `m.Open` is not public",
            "expected `Open`, found `m.Open`",
            "module `m` is not a value",
            "unknown module `n`",
        ]
    );
}

#[test]
fn enum_declarations_are_checked() {
    assert_eq!(
        errors(
            "fn main() {}
            enum None {}
            enum Twice { A, A, B(x: int, x: int) }
            struct Twice { a: int }
            enum Bad { A(x: Missing), B(y: void) }
            enum Itself { End, More(rest: Itself) }
            enum E { A(s: S) }
            struct S { e: E }
            struct Hidden { a: int }
            public enum Shown { A(h: Hidden) }"
        ),
        [
            "`Twice` is already defined",
            "an enum needs at least one variant",
            "variant `A` is already declared",
            "value `x` is already declared",
            "unknown type `Missing`",
            "`void` can only be used as a result type",
            "`Hidden` is not public, but variant `A` is",
            "struct `S` contains itself",
            "enum `Itself` contains itself",
        ]
    );
}

#[test]
fn enum_values_are_checked() {
    assert_eq!(
        errors(
            "enum E { A, B(x: int, y: u8) }
            struct P { x: int }
            fn main() {
                var e = E.A
                e = E.B(1, 2)
                e = E.B
                e = E.A()
                e = E.B(1)
                e = E.B(true, 300)
                e = E.B(x: 1, y: 2)
                e = E.C
                e = E.C(1)
                e = E
                e = E(1)
                e = 1
                e = P.x
                e = P.x(1)
                e.x = 1
                println(e.x)
                println(e)
                println(e == e)
                E.A = e
                e.f()
                e.x.f()
            }"
        ),
        [
            "variant `B` of `E` needs its values",
            "variant `A` of `E` holds no values",
            "`B` takes 2 arguments, but 1 was given",
            "integer literal does not fit in `u8`",
            "expected `int`, found `bool`",
            "the arguments of this call have no names",
            "enum `E` has no variant `C`",
            "enum `E` has no variant `C`",
            "type `E` is not a value",
            "`E` is an enum, so one of its variants must be named",
            "expected `E`, found `int`",
            "struct `P` has no function or constant `x`",
            "struct `P` has no function or constant `x`",
            "`E` has no fields",
            "`E` has no fields",
            "type `E` cannot be assigned to",
            "`E` has no `f`",
            "`E` has no fields",
        ]
    );
}

#[test]
fn match_must_cover_every_case() {
    assert_eq!(
        errors(
            "enum E { A, B(x: int), C }
            fn main() {
                let e = E.A
                match e { A => {} }
                match e { A, C => {}; B(_) => {} }
                match e { A => {}; else => {} }
                match e { }
                match true { true => {} }
                match true { true, false => {} }
                match 1 { 1 => {} }
                match \"\" { \"a\" => {} }
            }
            fn int f(e: E) { match e { A => return 1; B(x) => return x; C => {} } }
            fn int g(e: E) { match e { A => return 1; else => loop {} } }"
        ),
        [
            "this `match` does not cover `B` and `C`",
            "this `match` does not cover `A`, `B` and `C`",
            "this `match` does not cover `false`",
            "a `match` on `int` needs an `else`",
            "a `match` on `string` needs an `else`",
            "function `f` can end without returning `int`",
        ]
    );
}

#[test]
fn patterns_are_checked() {
    assert_eq!(
        errors(
            "enum E { A, B(x: int, y: int) }
            struct P { x: int }
            fn main() {
                let e = E.A
                let n: u8 = 1
                match e { A => {}; D => {}; else => {} }
                match e { A => {}; A => {}; else => {} }
                match e { A() => {}; B => {} }
                match e { A => {}; B(x) => println(x) }
                match e { A => {}; B(e, x) => {} }
                match e { A => {}; B(x, x) => {} }
                match e { A, B(x, _) => {} }
                match e { A => {}; B(x, _) => x = 2 }
                match e { 1 => {}; else => {} }
                match n { A => {}; else => {} }
                match n { 300 => {}; else => {} }
                match n { 1, 1 => {}; \"a\" => {}; else => {} }
                match n { 1 + 1 => {}; else => {} }
                match \"\" { \"{n}\" => {}; else => {} }
                match 1.5 { 1.5 => {}; else => {} }
                match P(x: 1) { else => {} }
                match missing { A => {}; B(x, y) => println(x) }
                match e { A => {}; B(x, _) => {} }
                println(x)
            }"
        ),
        [
            "enum `E` has no variant `D`",
            "`A` is already covered",
            "variant `A` of `E` holds no values",
            "variant `B` of `E` holds 2 values, but the pattern has 0",
            "variant `B` of `E` holds 2 values, but the pattern has 1",
            "`e` is already declared",
            "`x` is already declared",
            "a case with several patterns cannot name values",
            "`x` comes from a `match` and cannot change",
            "expected `E`, found `int`",
            "`A` is a variant of an enum, but this `match` is on `u8`",
            "integer literal does not fit in `u8`",
            "`1` is already covered",
            "expected `u8`, found `string`",
            "a pattern must be a variant or a literal",
            "a pattern must be a variant or a literal",
            "a `match` cannot be on `float`",
            "a `match` cannot be on `P`",
            "unknown name `missing`",
            "unknown name `x`",
        ]
    );
}

#[test]
fn a_module_and_an_enum_cannot_share_a_name() {
    let state = ("state", "public enum other { A }\npublic enum E { A }");
    let errors = check_modules(&[
        (
            "main",
            "import state\nimport state as E\nimport state as other\nimport state.{other}
            enum E { A }\nfn main() { let e = state.Nope.A\nlet f = state.E.B }",
        ),
        state,
    ])
    .unwrap_err();
    let messages: Vec<_> = errors.iter().map(|(_, e)| e.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "`E` is already defined or imported",
            "`other` is already defined or imported",
            "module `state` has no `Nope`",
            "enum `state.E` has no variant `B`",
        ]
    );
}

#[test]
fn low_level_variables_need_a_type() {
    let found = check("levelDefine: low\nfn main() { let a = 1 as u8 }").unwrap_err();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].message, "variables need a type in low-level files");
    assert_eq!(found[0].help.as_deref(), Some("write it, as in `a: u8`"));
    check("levelDefine: low\nfn main() { let a: u8 = 1\nvar b: string = \"\" }").unwrap();
}

/// The messages of a high-level program.
fn high(text: &str) -> Vec<String> {
    errors(&format!("levelDefine: high\n{text}"))
}

fn accepts_high(text: &str) {
    if let Err(errors) = check(&format!("levelDefine: high\n{text}")) {
        panic!("{errors:?}");
    }
}

#[test]
fn high_level_variables_keep_their_type() {
    assert_eq!(
        high(
            "x = 1\nx = 2.5\nx = \"a\"\ny: u8 = 1\ny = 300\ny: u8 = 2\nz += 1\nprint = 1\nint = 2\nw = println(1)"
        ),
        [
            "expected `int`, found `float`",
            "expected `int`, found `string`",
            "integer literal does not fit in `u8`",
            "`y` is already declared",
            "unknown name `z`",
            "function `print` cannot be assigned to",
            "`int` is a built-in type and cannot be redefined",
            "cannot store a value of type `void`",
        ]
    );
}

#[test]
fn a_variable_can_be_used_once_every_path_sets_it() {
    accepts_high(
        "a = 1
if a > 0:
    b = 1
    c = \"x\"
elif a < 0:
    b = 2
    c = \"y\"
else:
    if a == 0: b = 3
    else: b = 4
    c = \"z\"
println(b)
println(c)
match a:
    1: d = 1.5
    2: d = 2
    else: d = 3
println(d + 1)
fn f(a: int):
    if a > 1:
        r = 1
    else:
        return 0
    return r",
    );
    assert_eq!(
        high(
            "a = 1
if a > 0: b = 1
println(b)
while a > 0:
    c = 1
    println(c)
println(c)
if a > 0: d = 1
else: d = \"x\"
if a > 0: b = \"x\"
for i in 0..2:
    pass
println(i)"
        ),
        [
            "`b` may have no value here",
            "`c` may have no value here",
            "expected `int`, found `string`",
            "expected `int`, found `string`",
            "unknown name `i`",
        ]
    );
}

#[test]
fn results_of_high_level_functions_are_found_out() {
    accepts_high(
        "a = area(2)
a = 1.5
println(factorial(5) + 1)
if is_even(4): println(late() + \"!\")
nothing()
fn area(r: float): return r * r
fn factorial(n: int):
    if n < 2: return 1
    return n * factorial(n - 1)
fn is_even(n: int):
    if n == 0: return true
    return is_odd(n - 1)
fn is_odd(n: int):
    if n == 0: return false
    return is_even(n - 1)
fn late(): return later()
fn later(): return last()
fn last(): return \"x\"
fn nothing():
    if is_even(2): return
    nothing()",
    );
    assert_eq!(
        high(
            "a = f(1)
b: string = g()
fn f(n: int): return f(n - 1)
fn g(): return h()
fn h(): return g()
fn first(n: int):
    if n > 0: return 0
    return 1.5
fn some(n: int):
    if n > 0: return 1
fn none(): return println(1)
fn broken(): return missing
fn uses(): return broken() + 1
fn mixed(n: int):
    if n > 0: return
    return 1"
        ),
        [
            "the result type of `f` depends on itself",
            "the result type of `h` depends on itself",
            "the result type of `g` depends on itself",
            "expected `int`, found `float`",
            "function `some` can end without returning `int`",
            "cannot return a value of type `void`",
            "unknown name `missing`",
            "function `mixed` does not return a value",
        ]
    );
}

#[test]
fn long_chains_of_results_are_found_out() {
    let mut text = String::from("println(a0() + 1)\n");
    for i in 0..20_000 {
        text += &format!("fn a{i}(): return a{}()\n", i + 1);
    }
    text += "fn a20000(): return 1\n";
    accepts_high(&text);
}

#[test]
fn statements_outside_functions_are_checked() {
    assert_eq!(
        high(
            "total = 1\nfn f(): return total\nfn g(a: int):\n    a += 1\n    for i in 0..2: i = 3\n"
        ),
        ["loop variable `i` cannot change"]
    );
    let errors = check_modules(&[
        ("main", "levelDefine: high\nimport a\na.f()"),
        ("a", "levelDefine: high\npublic fn f(): pass\nf()"),
    ])
    .unwrap_err();
    let errors: Vec<_> = errors
        .iter()
        .map(|(m, e)| (*m, e.message.as_str()))
        .collect();
    assert_eq!(
        errors,
        [(
            1,
            "only the main file can have statements other than `name = value` outside functions"
        )]
    );
    assert_eq!(high("fn f(): pass"), ["program has no `main` function"]);
    assert_eq!(
        high("fn main(): return 1"),
        ["function `main` does not return a value"]
    );
}

#[test]
fn an_inferred_result_cannot_be_private() {
    assert_eq!(
        high("struct P:\n    x: int\npublic fn f(): return P(x: 1)\npass"),
        ["`P` is not public, but function `f` is"]
    );
}

#[test]
fn capitalized_bools_are_explained() {
    let found = check("levelDefine: high\nprintln(True)").unwrap_err();
    assert_eq!(found[0].help.as_deref(), Some("it is written `true`"));
}

#[test]
fn errors_in_functions_without_parameter_types_name_the_types() {
    let found = |text: &str| -> Vec<(String, Option<String>)> {
        let errors = check(&format!("levelDefine: high\n{text}")).unwrap_err();
        errors.into_iter().map(|e| (e.message, e.help)).collect()
    };
    // Once, though two calls cause it.
    assert_eq!(
        found("f(true, 1)\nf(\"a\", 2)\nfn f(a, b: int): println(a + b)"),
        [(
            "operator `+` cannot be applied to `bool` and `int`".to_string(),
            Some("here `a` is `bool`".to_string())
        )]
    );
    let errors = found("f(1, \"a\")\nfn f(a, b): println(a + b)");
    let help = errors[0].1.as_deref().unwrap();
    assert!(
        help.ends_with("(here `a` is `int` and `b` is `string`)"),
        "{help}"
    );
    // A function that is never called is checked as far as possible.
    assert_eq!(
        found("fn f(a): return a + missing")[0].0,
        "unknown name `missing`"
    );
    assert_eq!(found("fn f(a): return a + missing\nf(1)").len(), 1);
    assert_eq!(found("fn f(a): return a\nf(1, 2)").len(), 1);
    assert_eq!(found("fn f(a): return a\nf(println(1))").len(), 1);
    assert_eq!(found("fn f(a): return f(a)\nx = f(1)").len(), 1);
    assert_eq!(found("fn g(a: missing, b): return b\ng(1, 2)").len(), 1);
    // An error that all versions share does not hide those of one.
    let errors = found("fn f(a):\n  println(missing)\n  println(a + true)\nf(1)\nf(1.5)");
    let messages: Vec<_> = errors.iter().map(|(message, _)| message.as_str()).collect();
    let expected = "operator `+` cannot be applied to `int` and `bool`";
    assert_eq!(messages, ["unknown name `missing`", expected]);
    let errors = found("fn main(a): pass");
    assert_eq!(
        errors[0].0,
        "`main` cannot take parameters or return a value"
    );
    assert_eq!(errors.len(), 1);
}

#[test]
fn a_function_cannot_have_endless_versions() {
    let params: Vec<String> = (0..12).map(|i| format!("p{i}")).collect();
    let turned = format!("{}, p0", params[1..].join(", "));
    let swapped = format!("p1, p0, {}", params[2..].join(", "));
    let values =
        "1, 1.5, true, \"\", u8(1), i8(1), u16(1), i16(1), u32(1), i32(1), u64(1), uint(1)";
    let text = format!(
        "levelDefine: high\nf({values})\nfn f({}):\n    f({turned})\n    f({swapped})\n",
        params.join(", ")
    );
    let errors = check(&text).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "`f` is called with too many combinations of types"
    );
}

#[test]
fn high_level_division_gives_a_float() {
    let help = "`/` gives a `float`; for a whole number, use `//`";
    for text in [
        "n = 4\nn /= 2",
        "n = 4\nn = n / 2",
        "n: u8 = 4 / 2",
        "f(4 / 2)\nfn f(n: int): pass",
    ] {
        let found = check(&format!("levelDefine: high\n{text}")).unwrap_err();
        assert_eq!(found.len(), 1, "{text}");
        assert!(
            found[0].message.ends_with("found `float`"),
            "{text}: {}",
            found[0].message
        );
        assert_eq!(found[0].help.as_deref(), Some(help), "{text}");
    }
    // Literals next to it adapt.
    for text in [
        "10 / 5 == 2",
        "2 == 10 / 5",
        "1 + 1 / 2 > 1",
        "-(1 / 2) < 0",
        "1 / 2 // 1 == 0",
    ] {
        check(&format!("levelDefine: high\nprintln({text})"))
            .unwrap_or_else(|e| panic!("{text}: {e:?}"));
    }
    let found = check("levelDefine: high\nprintln(\"a\" / 2)").unwrap_err();
    assert_eq!(
        found[0].message,
        "operator `/` cannot be applied to `string` and `int`"
    );
}

#[test]
fn lists_have_elements_of_one_type() {
    let high = |text: &str| -> Vec<String> {
        let text = format!("levelDefine: high\n{text}");
        let found = check(&text).err().unwrap_or_default();
        found.into_iter().map(|error| error.message).collect()
    };
    for (text, error) in [
        ("a = [1, \"b\"]", "expected `int`, found `string`"),
        (
            "a: list[u8] = [1, 300]",
            "integer literal does not fit in `u8`",
        ),
        ("a = []", "nothing tells the type of the elements of `a`"),
        // Its own type would have no end.
        (
            "a = []\na.append(a)",
            "nothing tells the type of the elements of `a`",
        ),
        (
            "a = []\nb = []\na.append(b)\nb.append(a)",
            "nothing tells the type of the elements of `a`",
        ),
        (
            "f(1)\nf(true)\nfn f(x):\n    a = []\n    a.append([a])",
            "nothing tells the type of the elements of `a`",
        ),
        // Only the cause is reported.
        ("a = []\na.append(c)", "unknown name `c`"),
        (
            "println([])",
            "nothing tells the type of the elements of this list",
        ),
        ("a: list = [1]", "a `list` needs the type of its elements"),
        ("a: int[int] = 1", "`int` takes no types"),
        (
            "a: list[void] = []",
            "`void` can only be used as a result type",
        ),
        ("a = [1]\na.append(\"b\")", "expected `int`, found `string`"),
        ("a = [1]\na = a.append(2)", "`append` gives no value"),
        (
            "a = [1]\na.append()",
            "`append` takes 1 argument, but 0 were given",
        ),
        ("a = 1\na.append(2)", "`int` has no `append`"),
        ("a = [1]\na.sorted()", "`list[int]` has no `sorted`"),
        ("[1].sort()", "`sort` needs a variable to change"),
        ("a = 1\na.sort()", "`int` has no `sort`"),
        ("a = 1\na.find(1)", "`int` has no `find`"),
        ("a = [true]\na.sort()", "cannot sort values of type `bool`"),
        (
            "a = [1]\na.sort(1)",
            "`sort` takes 0 arguments, but 1 was given",
        ),
        (
            "a = [1]\na.insert(true, 1)",
            "expected an integer, found `bool`",
        ),
        ("a = [1]\na.insert(0, true)", "expected `int`, found `bool`"),
        ("a = [1]\na.pop(1.5)", "expected an integer, found `float`"),
        ("a = [1]\na.remove(\"b\")", "expected `int`, found `string`"),
        ("for a in [[1]]: a.pop()", "loop variable `a` cannot change"),
        (
            "a = []\na.sort()",
            "nothing tells the type of the elements of `a`",
        ),
        ("a = 1\nprintln(a[1:])", "cannot take a part of `int`"),
        (
            "a = [1]\nprintln(a[1.5:])",
            "expected an integer, found `float`",
        ),
        ("[1].append(2)", "`append` needs a variable to change"),
        ("a = 1\nprintln(a[0])", "cannot take an element of `int`"),
        (
            "a = [1]\nprintln(a[1.5])",
            "expected an integer, found `float`",
        ),
        (
            "a = [1]\nb = [true]\nprintln(a == b)",
            "operator `==` cannot be applied to `list[int]` and `list[bool]`",
        ),
        ("for i in 3: println(i)", "cannot go through `int`"),
        (
            "println(len(3))",
            "`len` takes a list, a map or a string, found `int`",
        ),
    ] {
        assert_eq!(high(text), [error], "{text}");
    }
    assert_eq!(
        errors_in_main("let a = [1]; a.append(2)"),
        ["`a` is declared with `let` and cannot change"]
    );
    assert_eq!(
        errors_in_main("let a = [1]; a[0] = 2"),
        ["`a` is declared with `let` and cannot change"]
    );
}

#[test]
fn an_empty_list_takes_its_type_from_its_uses() {
    for text in [
        "a = []\na.append(1)\nb: int = a[0]",
        "a = []\na = [1.5]\nb: float = a[0]",
        "a = []\nf(a)\nfn f(x: list[string]): pass",
        // Each needs the type of the one before.
        "a = []\nb = []\nc = []\nc.append(b)\nb.append(a)\na.append(1)\nd: list[list[list[int]]] = c",
        "x: list[float] = f(true)\nfn f(c):\n    r = []\n    if c: return r\n    r.append(0.5)\n    return r",
        "x: list[int] = twice([1])\nfn twice(items):\n    out = []\n    for i in items: out.append(i * 2)\n    return out",
        "x: list[int] = f()\nfn f():\n    out = []\n    out.append(g())\n    return out\nfn g(): return 1",
        "a: list[int] = []\na = []\na.append(1)",
        "struct T:\n    kids: list[T]\nt = T(kids: [])\nt.kids.append(t)",
    ] {
        check(&format!("levelDefine: high\n{text}")).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    }
}

#[test]
fn a_public_function_cannot_give_a_list_of_a_private_struct() {
    let text = "levelDefine: high\nstruct P:\n    x: int\npublic fn f(p: list[P]): pass\npublic fn g(): return [P(x: 1)]\npass";
    let found = check(text).unwrap_err();
    let messages: Vec<_> = found.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "`P` is not public, but function `f` is",
            "`P` is not public, but function `g` is"
        ]
    );
}

#[test]
fn unknown_methods_are_reported() {
    for (text, message) in [
        ("a.b.c.d()", "unknown name `a`"),
        ("f().g()", "`int` has no `g`"),
        ("[f()][0].g()", "`int` has no `g`"),
        ("(5).g(a)", "`int` has no `g`"),
    ] {
        let found = errors(&format!("fn main() {{ {text} }} fn int f() {{ return 1 }}"));
        assert!(found.contains(&message.to_string()), "{text}: {found:?}");
    }
}

#[test]
fn functions_that_can_fail_are_declared_below_the_high_level() {
    let fail = "fn int f() throws { throw \"a\" }\n";
    let message = "`f` can fail, but nothing handles its error";
    for (text, found) in [
        ("fn main() { f() }", vec![message]),
        ("fn main() { let a = 1 + f() }", vec![message]),
        ("fn main() { try { f() } catch { f() } }", vec![message]),
        ("fn main() { try { f() } catch e { println(e) } }", vec![]),
        ("fn main() throws { f() }", vec![]),
        (
            "fn main() { throw \"b\" }",
            vec!["nothing handles this error"],
        ),
        ("fn main() { try { throw \"b\" } catch { } }", vec![]),
        (
            "fn main() throws { throw 1 }",
            vec!["an error is a `string`, struct, enum or object, but this is `int`"],
        ),
        (
            "fn int g() throws { try { return 1 } catch { } }\nfn main() { }",
            vec!["function `g` can end without returning `int`"],
        ),
        (
            "fn int g() throws { try { return f() } catch e { throw e } }\nfn main() { }",
            vec![],
        ),
        (
            "fn main() { try { let a = 1 } catch e { println(a) } println(e) }",
            vec!["unknown name `a`", "unknown name `e`"],
        ),
        (
            "fn main() { try { } catch e { e = \"\" } }",
            vec!["`e` comes from a `catch` and cannot change"],
        ),
    ] {
        let text = format!("{fail}{text}").replace("} println(e)", "}\nprintln(e)");
        let messages: Vec<_> = check(&text)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, found, "{text}");
    }
}

#[test]
fn high_level_functions_that_can_fail_are_found() {
    let high = "levelDefine: high\npublic fn a(n):\n    if n > 0: b(n - 1)\npublic fn b(n: int):\n    if n == 5: raise \"five\"\n    a(n)\npublic fn c():\n    try: b(1)\n    except: pass\n";
    let main = |body: &str| format!("levelDefine: medium\nimport m\nfn main() {{ {body} }}");
    let found = |body: &str| {
        check_modules(&[("", &main(body)), ("m", high)])
            .err()
            .unwrap_or_default()
            .len()
    };
    assert_eq!(found("m.a(1)"), 1);
    assert_eq!(found("m.b(1)"), 1);
    assert_eq!(found("m.c()"), 0);
    // A variable has a value after `try` if both ways give it one.
    let text =
        "levelDefine: high\ntry:\n    a = 1\n    b = 1\nexcept: a = 2\nprintln(a)\nprintln(b)";
    let errors = check(text).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].message, "`b` may have no value here");
}

#[test]
fn strings_need_their_library_below_the_high_level() {
    let io = "levelDefine: low\npublic fn string read() { return \"\" }\npublic fn list[string] all() { return [\"\"] }\npublic fn take(text: string) { }";
    let found = |text: &str| {
        let errors = check_exactly(&[
            ("main", text),
            ("std.io", io),
            ("std.string", "levelDefine: low"),
        ]);
        errors.err().unwrap_or_default()
    };
    let message = "strings need `import std.string` at this level";
    for level in ["medium", "low"] {
        for body in [
            "fn main() { }\nfn f(a: string) { }",
            "fn main() { }\nfn list[string] f() { return [] }",
            "struct A { a: string }\nfn main() { }",
            "enum A { B(a: string) }\nfn main() { }",
            "fn main() { let a: string = \"a\"; let b: string = \"b\" }",
            "fn main() { for a in io.all() { } }",
            "fn main() { println(\"a\" + \"b\") }",
            "fn main() { println(\"a\" == \"b\") }",
            "fn main() { println(io.read() != \"b\") }",
            "fn main() { println(io.all() == io.all()) }",
            "fn main() { println(io.all().contains(\"b\")) }",
            "fn main() { println(string(1)) }",
            "fn main() { io.take(\"{1}\") }",
            "fn main() { println(\"{\"{1}\"}\") }",
            "fn main() throws { throw \"a{1}\" }",
            "fn main() { match io.read() { \"a\" => return\nelse => return } }",
        ] {
            let text = format!("levelDefine: {level}\nimport std.io\n{body}");
            let errors = found(&text);
            // One for each file is enough.
            assert_eq!(errors.len(), 1, "{text}: {errors:?}");
            assert_eq!(errors[0].1.message, message, "{text}");
            assert_eq!(
                found(&text.replace("std.io\n", "std.io\nimport std.string\n")),
                [],
                "{text}"
            );
        }
        for body in [
            "println(\"a\")\nprint(\"{1} {true} {io.read()} {io.all()}\")",
            "println(io.read())\nio.take(\"a\")\nio.take(io.read())",
            "try { throw \"a\" } catch e { println(e)\nprintln(\"no: {e}\")\nio.take(e) }",
            "try { throw \"a\" } catch e { try { throw e } catch { } }",
            "println(int(io.read()))",
        ] {
            let body = match level {
                "low" => body.replace("int(io.read())", "io.read().parse::<i32>()"),
                _ => body.to_string(),
            };
            let text =
                format!("levelDefine: {level}\nimport std.io\nfn main() throws {{\n{body}\n}}");
            assert_eq!(found(&text), [], "{text}");
        }
    }
    let inferred = "levelDefine: medium\nimport std.io\nfn main() { let a = io.read() }";
    assert_eq!(found(inferred)[0].1.message, message);
    assert_eq!(found("levelDefine: high\na = \"b\" + \"{1}\""), []);
}

#[test]
fn low_files_name_the_size_of_numbers() {
    for (body, message) in [
        ("let a: int = 1;", "there is no `int` at the low level"),
        ("let a: uint = 1;", "there is no `uint` at the low level"),
        (
            "let a: float = 1.0;",
            "there is no `float` at the low level",
        ),
        (
            "let a: list[int] = [];",
            "there is no `int` at the low level",
        ),
        (
            "println(int(1));",
            "`int(...)` does not convert at the low level",
        ),
        (
            "println(u8(1));",
            "`u8(...)` does not convert at the low level",
        ),
        // Whole numbers are `i32`, unless something else is wanted.
        (
            "println(3000000000);",
            "integer literal does not fit in `i32`",
        ),
        ("let a: u8 = 1 + 2 as i32;", "expected `u8`, found `i32`"),
        (
            "let a: i64 = 1; let b: i32 = a;",
            "expected `i32`, found `i64`",
        ),
        (
            "let a: f64 = 1.5; let b: i32 = a;",
            "expected `i32`, found `f64`",
        ),
        (
            "println(\"1\" as i32);",
            "cannot convert `string` to `i32` with `as`",
        ),
        (
            "println(1.parse::<i32>());",
            "`parse` converts a string, found `i32`",
        ),
        (
            "println(\"1\".parse::<bool>());",
            "cannot convert to `bool`",
        ),
        ("println(1 as bool);", "cannot convert to `bool`"),
        (
            "println(\"1\".parse());",
            "nothing tells the type to convert to",
        ),
    ] {
        let found = errors(&format!("levelDefine: low\nfn main() throws {{ {body} }}"));
        assert_eq!(found, [message], "{body}");
    }
    for body in [
        "let a: i64 = 3000000000; let b: u8 = 200; let c: f64 = 1.0;",
        "println(3000000000 as i64); println(1.9 as u8); println(\"1\".parse::<u16>());",
        "let a: list[i32] = [1, 2]; for i in 0..len(a) { println(a[i]); }",
        "let a: i32 = 1 + 2;",
    ] {
        check(&format!("levelDefine: low\nfn main() throws {{ {body} }}")).unwrap();
    }
    let found = errors("levelDefine: low\nfn main() { println(\"1\".parse::<i32>()); }");
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn structs_and_enums_are_equal_or_not_but_have_no_order() {
    accepts_high(
        "struct P:\n    x: int\nenum E:\n    A\n    B(p: P)\na = [P(x: 1)]\nprintln(a.contains(a[0]) and a[0] == a[0])\nprintln(E.A != E.B(a[0]))",
    );
    assert_eq!(
        high(
            "struct P:\n    x: int\nstruct Q:\n    x: int\np = P(x: 1)\nprintln(p < p)\nprintln(p == Q(x: 1))"
        ),
        [
            "operator `<` cannot be applied to `P` and `P`",
            "operator `==` cannot be applied to `P` and `Q`"
        ]
    );
}

#[test]
fn nothing_but_an_error_leaves_a_finally() {
    assert_eq!(
        errors(
            "fn main() { while true { try { break } finally { break } } }
             fn int f() { for i in 0..3 { try { } finally { continue } }; try { return 1 } finally { return 2 } }"
        ),
        [
            "`break` cannot leave a `finally`",
            "`continue` cannot leave a `finally`",
            "`return` cannot leave a `finally`"
        ]
    );
    // These stay inside.
    check("fn main() { try { } finally { for i in 0..3 { if i == 1 { continue }; break } } }")
        .unwrap();
    assert_eq!(
        errors("fn main() { try { } finally { throw \"a\" } }"),
        ["nothing handles this error"]
    );
    assert_eq!(
        errors("fn main() { try { throw \"a\" } finally { } }"),
        ["nothing handles this error"]
    );
    assert_eq!(
        errors("fn main() { }\nfn int f() { try { println(1) } finally { println(2) } }"),
        ["function `f` can end without returning `int`"]
    );
    check("fn main() { }\nfn int f() { try { return 1 } finally { println(2) } }").unwrap();
    check("fn main() { }\nfn int f() throws { try { println(1) } finally { throw \"a\" } }")
        .unwrap();
}

#[test]
fn a_finally_knows_only_the_variables_that_surely_have_a_value() {
    accepts_high("try: a = 1\nexcept: a = 2\nfinally: b = 3\nprintln(a + b)");
    assert_eq!(
        high("try: a = 1\nfinally: println(a)"),
        ["`a` may have no value here"]
    );
    assert_eq!(
        high("try: a = 1\nexcept: pass\nfinally: pass\nprintln(a)"),
        ["`a` may have no value here"]
    );
}

#[test]
fn only_lists_of_the_same_type_are_joined() {
    accepts_high("a = [1] + []\nb: list[u8] = [] + [2]\nc = [] + a\nc += [3]");
    let found = check("levelDefine: high\na = [1]\nb = a + 2\nc = a + [\"x\"]").unwrap_err();
    assert_eq!(
        found[0].message,
        "operator `+` cannot be applied to `list[int]` and `int`"
    );
    assert_eq!(
        found[0].help.as_deref(),
        Some("add one value with `append`, or put it in a list, as in `[value]`")
    );
    assert_eq!(found[1].message, "expected `int`, found `string`");
}

#[test]
fn maps_are_checked() {
    for (text, error) in [
        (
            "m = {}",
            "nothing tells the types of the keys and values of `m`",
        ),
        (
            "println({})",
            "nothing tells the types of the keys and values of this map",
        ),
        ("m = {1.5: 1}", "the keys of a map cannot be `float`"),
        (
            "m: map[list[int], int] = {}",
            "the keys of a map cannot be `list[int]`",
        ),
        (
            "m = {\"a\": 1, \"b\": \"c\"}",
            "expected `int`, found `string`",
        ),
        ("m = {\"a\": 1, 2: 3}", "expected `string`, found `int`"),
        ("m = {\"a\": 1}\nm[1] = 2", "expected `string`, found `int`"),
        (
            "m = {\"a\": 1}\nm[\"b\"] = \"c\"",
            "expected `int`, found `string`",
        ),
        (
            "m = {\"a\": 1}\nm.insert(1, 2)",
            "`map[string, int]` has no `insert`",
        ),
        (
            "m = {\"a\": 1}\nm.append(2)",
            "`map[string, int]` has no `append`",
        ),
        (
            "m = {\"a\": 1}\nm.find(\"a\")",
            "`map[string, int]` has no `find`",
        ),
        ("m = [1]\nm.keys()", "`list[int]` has no `keys`"),
        (
            "m = {\"a\": 1}\nm.get(\"a\")",
            "`get` takes 2 arguments, but 1 was given",
        ),
        (
            "m: map[int] = {}",
            "a `map` needs the types of its keys and values",
        ),
        (
            "m: map = {}",
            "a `map` needs the types of its keys and values",
        ),
        (
            "m: list[int, int] = []",
            "a `list` has a single type of elements",
        ),
        (
            "println({1: 2} + {3: 4})",
            "operator `+` cannot be applied to `map[int, int]` and `map[int, int]`",
        ),
    ] {
        let text = format!("levelDefine: high\n{text}\n");
        assert_eq!(errors(&text), [error], "{text}");
    }
    assert_eq!(
        errors_in_main("let m = {1: 2}; m[3] = 4"),
        ["`m` is declared with `let` and cannot change"]
    );
    // Below the high level, a map with strings needs their library, as a list does.
    let text = "levelDefine: medium\nfn main() { let m = {\"a\": 1} }";
    assert_eq!(check_exactly(&[("main", text)]).unwrap_err().len(), 1);
}

#[test]
fn defaults_of_parameters_are_checked() {
    for (text, error) in [
        (
            "fn f(a: int = 1, b: int) { }",
            "`b` needs a default too, since the parameter before it has one",
        ),
        (
            "fn f(a: u8 = 300) { }",
            "integer literal does not fit in `u8`",
        ),
        ("fn f(a: int = \"x\") { }", "expected `int`, found `string`"),
        (
            "fn f(a: int = 1 + 1) { }",
            "a default has to be a plain value",
        ),
        (
            "fn f(a: int, b: int = 1) { f() }",
            "`f` takes 1 to 2 arguments, but 0 were given",
        ),
        (
            "fn f(a: int, b: int = 1) { f(1, 2, 3) }",
            "`f` takes 1 to 2 arguments, but 3 were given",
        ),
    ] {
        assert_eq!(
            errors(&format!("{text}\nfn main() {{ }}")),
            [error],
            "{text}"
        );
    }
}

#[test]
fn handlers_are_checked() {
    let start = "struct A { x: int }\nstruct B { x: int }\nfn f() throws { throw A(x: 1) }\n";
    let partial = "`f` can fail with other errors than those handled here";
    for (body, found) in [
        (
            "try { f() } catch A as e { println(e.x) } catch { }",
            vec![],
        ),
        ("try { f() } catch A as e { println(e.x) }", vec![partial]),
        ("try { try { f() } catch A { } } catch { }", vec![]),
        ("try { throw A(x: 1) } catch A { }", vec![]),
        (
            "try { throw B(x: 1) } catch A { }",
            vec!["nothing handles this error"],
        ),
        (
            "try { f() } catch A { throw B(x: 1) } catch { }",
            vec!["nothing handles this error"],
        ),
        (
            "try { f() } catch A { } catch A { } catch { }",
            vec!["the errors of this type are already handled above"],
        ),
        (
            "try { f() } catch { } catch A { }",
            vec!["the one before it already handles every error"],
        ),
        ("try { f() } catch Nope { }", vec!["unknown type `Nope`"]),
        (
            "try { f() } catch int as e { }",
            vec!["`int` is not a struct, enum or class"],
        ),
        (
            "try { f() } catch A as e { e = A(x: 2) } catch { }",
            vec!["`e` comes from a `catch` and cannot change"],
        ),
    ] {
        let messages: Vec<_> = check(&format!("{start}fn main() {{ {body} }}"))
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|error| error.message)
            .collect();
        assert_eq!(messages, found, "{body}");
    }
}

#[test]
fn functions_declare_their_result_and_who_can_use_them() {
    for level in ["medium", "low"] {
        check(&format!(
            "levelDefine: {level}\nprivate struct P {{ x: u8, public y: u8 }}\n\
             private enum E {{ A }}\nprivate fn P a() {{ return P(x: 1, y: 2) }}\n\
             fn list[u8] b() throws {{ return [a().x] }}\nfn void c() {{ }}\nfn main() {{ }}"
        ))
        .unwrap();
        assert_eq!(
            errors(&format!(
                "levelDefine: {level}\nfn main() {{ }}\nfn u8 f(a: bool) {{ return a }}"
            )),
            ["expected `u8`, found `bool`"]
        );
    }
    check(
        "levelDefine: high\nprivate struct A:\n    x: int\n\
         private fn f() -> int: return A(x: 1).x\nprintln(f())",
    )
    .unwrap();
}

fn low_errors(body: &str) -> Vec<String> {
    errors(&format!(
        "levelDefine: low\nstruct Node {{ value: i32, next: *Node }}\nfn main() {{\n\
         var x: i32 = 1\nlet y: i32 = 2\nvar p: *i32 = &x\nvar n: Node = Node(value: 1, next: null)\n\
         {body}\n}}"
    ))
}

#[test]
fn what_pointers_lead_to_needs_unsafe() {
    let using = "using what a pointer points to needs `unsafe`";
    for (body, wanted) in [
        ("println(*p)", using),
        ("*p = 1", using),
        ("println(p[0])", using),
        ("p[0] += 1", using),
        ("println(n.next.value)", using),
        ("n.next.value = 1", using),
        ("p = p + 1", "moving a pointer needs `unsafe`"),
        ("p -= 1", "moving a pointer needs `unsafe`"),
        (
            "let q: *u8 = p as *u8",
            "changing the type of a pointer needs `unsafe`",
        ),
        (
            "let q: *u8 = 16 as *u8",
            "making a pointer from an address needs `unsafe`",
        ),
    ] {
        assert_eq!(low_errors(body), [wanted], "{body}");
        check(&format!(
            "levelDefine: low\nstruct Node {{ value: i32, next: *Node }}\nfn main() {{\n\
             var x: i32 = 1\nvar p: *i32 = &x\nvar n: Node = Node(value: 1, next: null)\n\
             unsafe {{ if true {{ {body} }} }}\n}}"
        ))
        .unwrap();
    }
    // The block ends with its own rights.
    assert_eq!(low_errors("unsafe { }\n*p = 1"), [using]);
    assert_eq!(
        low_errors("println(p as u64)\nprintln(p == null)\nn.next = &n\n*p = true"),
        [using, "expected `i32`, found `bool`"]
    );
}

#[test]
fn addresses_are_of_plain_variables() {
    for (body, wanted) in [
        ("p = &y", "`y` is declared with `let` and cannot change"),
        (
            "p = &(x + 1)",
            "only a variable or a part of it has an address",
        ),
        (
            "var l: list[i32] = [1]\np = &l[0]",
            "a part of `list[i32]` has no lasting address",
        ),
        (
            "var l: list[i32] = [1]\nlet q: *i32 = &l",
            "a pointer cannot lead to `list[i32]`",
        ),
        ("let q: *u8 = &x", "expected `*u8`, found `*i32`"),
        ("x = null", "expected `i32`, found `null`"),
        ("println(null)", "nothing tells the type of this `null`"),
        (
            "println(p < p)",
            "operator `<` cannot be applied to `*i32` and `*i32`",
        ),
        ("println(p as u32)", "cannot convert `*i32` to `u32`"),
        ("unsafe { println(*x) }", "`*` needs a pointer, found `i32`"),
        (
            "let q: *list[i32] = &x",
            "a pointer cannot lead to `list[i32]`",
        ),
    ] {
        assert_eq!(low_errors(body), [wanted], "{body}");
    }
    assert_eq!(
        errors(
            "levelDefine: low\nstruct A { b: *B }\nstruct B { a: *A, l: list[u8] }\nfn main() { }"
        ),
        [
            "a pointer cannot lead to `B`",
            "a pointer cannot lead to `A`"
        ][..1]
    );
}

#[test]
fn nothing_but_an_error_leaves_a_defer() {
    assert_eq!(
        low_errors("defer { return }"),
        ["`return` cannot leave a `defer`"]
    );
    assert_eq!(
        low_errors("loop { defer { break } }"),
        ["`break` cannot leave a `defer`"]
    );
    assert_eq!(
        low_errors("loop { defer { continue } }"),
        ["`continue` cannot leave a `defer`"]
    );
    assert!(low_errors_none("loop { defer { loop { break } }; break }"));
    // A variable of the block is only known after it.
    assert_eq!(
        low_errors("defer println(late)\nlet late: i32 = 1"),
        ["unknown name `late`"]
    );
}

fn low_errors_none(body: &str) -> bool {
    check(&format!("levelDefine: low\nfn main() {{ {body} }}")).is_ok()
}

#[test]
fn constants_do_not_run_functions_that_use_something_wrong() {
    for (wrong, name) in [
        ("const Q: nope = 1", "Q"),
        ("var q: nope = 1", "q"),
        ("const fn nope q() { return 1 }", "q()"),
    ] {
        for body in [
            format!("return {name}"),
            format!("let n = {name}; return n"),
            format!("var n = 0; n = {name}; return 1 / n"),
            format!("if {name} == 1 {{ return 1 }}\nlet zero = 0; return 1 / zero"),
            format!("var n = 0; while n < 1 {{ n += {name} }}\nreturn n"),
        ] {
            let text = format!(
                "{wrong}\nconst P = f()\nconst fn int f() {{ {body} }}\nfn main() {{ println(P) }}"
            );
            assert_eq!(errors(&text), ["unknown type `nope`"], "{text}");
        }
    }
}

#[test]
fn names_of_arguments_have_to_fit() {
    assert_eq!(
        errors(
            "levelDefine: medium
fn main() {
                f(1, d: 2)
                f(1, a: 2)
                f(b: 1, a: 2)
                f(a: 1, 2)
                f(b: 2)
                f(1, 2, 3, c: 4)
                C(1, size: 2, size: 3)
                C(sizes: 2)
                var items = [1]; items.append(item: 2)
            }
            fn f(a: int, b: int = 0, c: int = 0) {}
            class C { x: int; fn init(self, x: int, size: int = 0) { self.x = x + size } }"
        ),
        [
            "`f` has no parameter `d`",
            "`a` already has a value",
            "`a` comes before `b`",
            "a value without a name cannot follow one with a name",
            "parameter `a` of `f` has no value",
            "`c` already has a value",
            "`size` already has a value",
            "`C` has no parameter `sizes`",
            "the arguments of this call have no names",
        ]
    );
}

#[test]
fn decimals_do_not_mix_with_floats() {
    assert_eq!(
        errors(
            "fn main() {
                let price: decimal = 1.5
                let rate = 0.5
                let count = 2
                println(price * rate)
                println(price * count)
                println(price ** 2)
                let next: decimal = rate
                let whole: int = price
                let long: decimal = 0.1234567890123456789012345678901234567891
                let large: decimal = 100000000000000000000000000000000000000
                let by_price = {price: 1}
                println(price & price)
            }
            const T: decimal = 0.5
            const U = T + T"
        ),
        [
            "calculating with a `decimal` cannot run while compiling",
            "operator `*` cannot be applied to `decimal` and `float`",
            "operator `*` cannot be applied to `decimal` and `int`",
            "operator `**` cannot be applied to `decimal` and `decimal`",
            "expected `decimal`, found `float`",
            "expected `int`, found `decimal`",
            "this number has too many digits for a `decimal`",
            "this number has too many digits for a `decimal`",
            "the keys of a map cannot be `decimal`",
            "operator `&` cannot be applied to `decimal` and `decimal`",
        ]
    );
    let high =
        "levelDefine: high\nrate = 0.5\nprice: decimal = 2\nprintln(price * rate)\nprice = rate";
    assert_eq!(
        errors(high),
        [
            "operator `*` cannot be applied to `decimal` and `float`",
            "expected `decimal`, found `float`",
        ]
    );
}
