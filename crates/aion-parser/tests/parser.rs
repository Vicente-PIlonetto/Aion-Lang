use aion_ast::{Expr, ExprKind, Program};
use aion_diagnostics::Diagnostic;

fn parse(text: &str) -> Result<Program, Vec<Diagnostic>> {
    let out = aion_lexer::lex(text);
    assert_eq!(out.diagnostics, []);
    aion_parser::parse(&out.tokens)
}

fn errors(text: &str) -> Vec<String> {
    let errors = parse(text).expect_err("expected a syntax error");
    errors.into_iter().map(|d| d.message).collect()
}

/// Prints an expression as an S-expression, which makes grouping visible.
fn show(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Str(s) => format!("{s:?}"),
        ExprKind::Name(n) => n.clone(),
        ExprKind::Unary { op, operand } => format!("({} {})", op.symbol(), show(operand)),
        ExprKind::Binary { op, lhs, rhs } => {
            format!("({} {} {})", op.symbol(), show(lhs), show(rhs))
        }
        ExprKind::Call { callee, args } => {
            let args: Vec<String> = args.iter().map(show).collect();
            format!("{}[{}]", callee.text, args.join(" "))
        }
    }
}

fn body(statements: &str) -> Vec<String> {
    let program = parse(&format!("fn main() {{\n{statements}\n}}")).unwrap();
    program.functions[0].body.iter().map(show).collect()
}

#[test]
fn parses_the_hello_world_example() {
    let program = parse(include_str!("../../../examples/hello.aion")).unwrap();
    let namespace: Vec<_> = program
        .namespace
        .unwrap()
        .segments
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(namespace, ["examples", "hello"]);
    assert_eq!(program.functions[0].name.text, "main");
    assert_eq!(
        show(&program.functions[0].body[0]),
        "print[\"Hello, AION!\"]"
    );
}

#[test]
fn parses_imports() {
    let program = parse("import std.io\nimport a; fn main() {}").unwrap();
    let last: Vec<_> = program
        .imports
        .iter()
        .map(|i| i.path.segments.last().unwrap().text.as_str())
        .collect();
    assert_eq!(last, ["io", "a"]);
}

#[test]
fn operator_precedence_and_associativity() {
    assert_eq!(body("1 + 2 * 3 - 4"), ["(- (+ 1 (* 2 3)) 4)"]);
    assert_eq!(body("(1 + 2) * 3"), ["(* (+ 1 2) 3)"]);
    assert_eq!(
        body("a || b && c == d + 1"),
        ["(|| a (&& b (== c (+ d 1))))"]
    );
    assert_eq!(body("-1 * !!x"), ["(* (- 1) (! (! x)))"]);
}

#[test]
fn comparisons_do_not_chain() {
    assert_eq!(
        errors("fn main() { 1 < 2 < 3 }"),
        ["comparison operators cannot be chained"]
    );
    assert_eq!(body("(1 < 2) == true"), ["(== (< 1 2) true)"]);
}

#[test]
fn a_line_break_or_semicolon_ends_a_statement() {
    assert_eq!(body("f(); g()\nh();;"), ["f[]", "g[]", "h[]"]);
    assert_eq!(body("a\n-b"), ["a", "(- b)"]);
    assert_eq!(body("a\n(b)"), ["a", "b"]);
    assert_eq!(
        errors("fn main() { f() g() }"),
        ["expected a line break or `;`, found name `g`"]
    );
}

#[test]
fn expressions_continue_after_an_operator_or_inside_parentheses() {
    assert_eq!(body("1 +\n2"), ["(+ 1 2)"]);
    assert_eq!(body("(1\n+ 2)"), ["(+ 1 2)"]);
    assert_eq!(body("f(\n1\n- 2,\n3,\n)"), ["f[(- 1 2) 3]"]);
}

#[test]
fn a_leading_operator_explains_the_line_break_rule() {
    let d = &parse("fn main() {\n1\n+ 2\n}").unwrap_err()[0];
    assert_eq!(d.message, "expected an expression, found `+`");
    assert!(
        d.help
            .as_ref()
            .unwrap()
            .contains("end of the previous line")
    );
}

#[test]
fn reports_every_bad_statement_and_function() {
    assert_eq!(
        errors("fn a() {\n f(,\n)\n *\n ok()\n}\nfn () {}\nfn b() { 1 + }"),
        [
            "expected an expression, found `,`",
            "expected an expression, found `*`",
            "expected a function name, found `(`",
            "expected an expression, found `}`",
        ]
    );
}

#[test]
fn unimplemented_features_say_so_once() {
    assert_eq!(
        errors("class A {\n fn x() {}\n}\nfn main() {\n let a = 1\n if a {\n b()\n }\n}"),
        [
            "`class` is not supported yet",
            "`let` is not supported yet",
            "`if` is not supported yet",
        ]
    );
    assert_eq!(
        errors("fn f(a: int) {}"),
        ["function parameters are not supported yet"]
    );
    assert_eq!(
        errors("fn f() -> int {}"),
        ["return types are not supported yet"]
    );
}

#[test]
fn unclosed_block_points_at_its_opening_brace() {
    let errors = parse("fn main() {\n f()\n").unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].message, "this block is never closed");
    assert_eq!(errors[0].span.start, 10);
}

#[test]
fn extreme_nesting_is_an_error_not_a_crash() {
    let too_deep = ["expression is too complex"];
    let n = 100_000;
    let parens = format!("fn main() {{ {}1{} }}", "(".repeat(n), ")".repeat(n));
    assert_eq!(errors(&parens), too_deep);
    assert_eq!(
        errors(&format!("fn main() {{ {}1 }}", "-".repeat(n))),
        too_deep
    );
    assert_eq!(
        errors(&format!("fn main() {{ 1{} }}", " + 1".repeat(n))),
        too_deep
    );
}

#[test]
fn never_panics_on_damaged_input() {
    let text = include_str!("../../../examples/expressions.aion");
    let tokens = aion_lexer::lex(text).tokens;
    let (eof, rest) = tokens.split_last().unwrap();
    for i in 0..rest.len() {
        let mut cut = rest[..i].to_vec();
        cut.push(eof.clone());
        let _ = aion_parser::parse(&cut);

        let mut without_one = tokens.clone();
        without_one.remove(i);
        let _ = aion_parser::parse(&without_one);
    }
}
