use isimud_ast::{
    Access, Block, Case, Expr, ExprKind, ImportKind, Level, Pattern, Program, Step, Stmt,
    TemplatePart, TypeRef,
};
use isimud_diagnostics::Diagnostic;

fn parse(text: &str) -> Result<Program, Vec<Diagnostic>> {
    let out = isimud_lexer::lex_at(text, Level::Medium);
    assert_eq!(out.diagnostics, []);
    isimud_parser::parse(&out.tokens, out.level)
}

fn errors(text: &str) -> Vec<String> {
    let errors = parse(text).expect_err("expected a syntax error");
    errors.into_iter().map(|d| d.message).collect()
}

/// Prints an expression as an S-expression, which makes grouping visible.
fn show(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Function(index) => format!("(fn {index})"),
        ExprKind::Conditional {
            condition,
            value,
            otherwise,
        } => format!(
            "({} if {} else {})",
            show(value),
            show(condition),
            show(otherwise)
        ),
        ExprKind::Match {
            subject,
            cases,
            otherwise,
        } => format!(
            "(match {} {{{}}})",
            show(subject),
            show_cases(cases, otherwise.as_ref())
        ),
        ExprKind::Chain { first, rest } => {
            let rest = rest
                .iter()
                .map(|(op, value)| format!(" {} {}", op.symbol(), show(value)));
            format!("({}{})", show(first), rest.collect::<String>())
        }
        ExprKind::Comprehension { value, clauses, .. } => {
            let names = clauses
                .iter()
                .map(|clause| format!(" for {}", clause.name.text));
            format!("[{}{}]", show(value), names.collect::<String>())
        }
        ExprKind::Types(types) => {
            let types: Vec<_> = types.iter().map(ToString::to_string).collect();
            types.join(", ")
        }
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Float(n, _) => format!("{n:?}"),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Null => "null".to_string(),
        ExprKind::Str(s) => format!("{s:?}"),
        ExprKind::Char(value) => format!("{value:?}"),
        ExprKind::Bytes(s) => format!("b{s:?}"),
        ExprKind::Repeat { value, length } => format!("[{}; {length}]", show(value)),
        ExprKind::Template(parts) => {
            let parts: Vec<_> = parts
                .iter()
                .map(|part| match part {
                    TemplatePart::Text(text) => format!("{text:?}"),
                    TemplatePart::Value(value) => show(value),
                })
                .collect();
            format!("(join {})", parts.join(" "))
        }
        ExprKind::Name(n) => n.clone(),
        ExprKind::Unary { op, operand } => format!("({} {})", op.symbol(), show(operand)),
        ExprKind::Binary { op, lhs, rhs } => {
            format!("({} {} {})", op.symbol(), show(lhs), show(rhs))
        }
        ExprKind::Call {
            path, callee, args, ..
        } => {
            let args: Vec<String> = args
                .iter()
                .map(|arg| match &arg.name {
                    Some(name) => format!("{}: {}", name.text, show(&arg.value)),
                    None => show(&arg.value),
                })
                .collect();
            let path: String = path.iter().map(|name| name.text.clone() + ".").collect();
            format!("{path}{}[{}]", callee.text, args.join(" "))
        }
        ExprKind::Field { base, name } => format!("{}.{}", show(base), name.text),
        ExprKind::Tuple(values) => {
            let values: Vec<_> = values.iter().map(show).collect();
            format!("({})", values.join(", "))
        }
        ExprKind::Part(index) => format!("#{index}"),
        ExprKind::List(elements) => {
            let elements: Vec<_> = elements.iter().map(show).collect();
            format!("[{}]", elements.join(" "))
        }
        ExprKind::Map { keys, values } => {
            let pairs: Vec<_> = keys
                .iter()
                .zip(values)
                .map(|(key, value)| format!("{}: {}", show(key), show(value)))
                .collect();
            format!("{{{}}}", pairs.join(" "))
        }
        ExprKind::Index { base, index } => format!("({})[{}]", show(base), show(index)),
        ExprKind::Convert {
            value,
            ty,
            is_parse: false,
        } => format!("({} as {ty})", show(value)),
        ExprKind::Convert { value, ty, .. } => format!("{}.parse::<{ty}>()", show(value)),
        ExprKind::Slice {
            base, start, end, ..
        } => {
            let end_of = |end: &Option<Box<Expr>>| end.as_deref().map(show).unwrap_or_default();
            format!("({})[{}..{}]", show(base), end_of(start), end_of(end))
        }
        ExprKind::Method {
            base, name, args, ..
        } => {
            let args: Vec<_> = args.iter().map(|arg| show(&arg.value)).collect();
            format!("({}).{}[{}]", show(base), name.text, args.join(" "))
        }
    }
}

fn show_type(ty: &Option<TypeRef>) -> String {
    ty.as_ref().map_or(String::new(), |t| format!(": {t}"))
}

fn show_pattern(pattern: &Pattern) -> String {
    match pattern {
        Pattern::Variant { name, values: None } => name.text.clone(),
        Pattern::Variant {
            name,
            values: Some(values),
        } => {
            let values: Vec<_> = values.iter().map(|name| name.text.as_str()).collect();
            format!("{}({})", name.text, values.join(" "))
        }
        Pattern::Literal(value) => show(value),
        Pattern::Range {
            start,
            end,
            inclusive,
        } => {
            let dots = if *inclusive { "..=" } else { ".." };
            format!("{}{dots}{}", show(start), show(end))
        }
        Pattern::Type { ty, name } => match name {
            Some(name) => format!("{ty} as {}", name.text),
            None => ty.to_string(),
        },
    }
}

fn show_cases(cases: &[Case], otherwise: Option<&Block>) -> String {
    let cases = cases.iter().map(|case| {
        let patterns: Vec<_> = case.patterns.iter().map(show_pattern).collect();
        let guard = case.guard.as_ref();
        let guard = guard.map_or(String::new(), |guard| format!(" if {}", show(guard)));
        format!(
            "{}{guard} => {}",
            patterns.join(", "),
            show_block(&case.body)
        )
    });
    let last = otherwise.map(|body| format!("else => {}", show_block(body)));
    cases.chain(last).collect::<Vec<_>>().join("; ")
}

fn show_block(block: &Block) -> String {
    let statements: Vec<String> = block.statements.iter().map(show_stmt).collect();
    format!("{{{}}}", statements.join("; "))
}

fn show_stmt(s: &Stmt) -> String {
    match s {
        Stmt::Global(names) => {
            let names: Vec<_> = names.iter().map(|name| name.text.as_str()).collect();
            format!("(global {})", names.join(" "))
        }
        Stmt::Declare { .. } | Stmt::ForSteps { .. } => unreachable!("no test shows these"),
        Stmt::Let {
            name,
            mutable,
            ty,
            value,
        } => {
            let keyword = if *mutable { "var" } else { "let" };
            format!("{keyword} {}{} = {}", name.text, show_type(ty), show(value))
        }
        Stmt::Unpack { parts, value, .. } => {
            let parts: Vec<_> = parts.iter().map(show_stmt).collect();
            format!("{} from {}", parts.join(" & "), show(value))
        }
        Stmt::Together(all) => all.iter().map(show_stmt).collect::<Vec<_>>().join(" & "),
        Stmt::Assign { target, op, value } => {
            let op = op.map_or("", |op| op.symbol());
            let mut place = target.variable.text.clone();
            for step in &target.steps {
                place = match step {
                    Step::Field(name) => format!("{place}.{}", name.text),
                    Step::Index(index) => format!("{place}[{}]", show(index)),
                    Step::Deref(_) => format!("(*{place})"),
                };
            }
            format!("{place} {op}= {}", show(value))
        }
        Stmt::For {
            name,
            start,
            end,
            inclusive,
            body,
        } => {
            let dots = if *inclusive { "..=" } else { ".." };
            let range = format!("{}{dots}{}", show(start), show(end));
            format!("for {} in {range} {}", name.text, show_block(body))
        }
        Stmt::ForEach {
            name, list, body, ..
        } => {
            format!("for {} in {} {}", name.text, show(list), show_block(body))
        }
        Stmt::Return { value: None, .. } => "return".to_string(),
        Stmt::Return { value: Some(v), .. } => format!("return {}", show(v)),
        Stmt::Expr(e) => show(e),
        Stmt::If {
            branches,
            otherwise,
        } => {
            let mut parts: Vec<String> = branches
                .iter()
                .map(|b| format!("if {} {}", show(&b.condition), show_block(&b.body)))
                .collect();
            parts.extend(otherwise.as_ref().map(show_block));
            parts.join(" else ")
        }
        Stmt::While { condition, body } => {
            format!("while {} {}", show(condition), show_block(body))
        }
        Stmt::Loop { body } => format!("loop {}", show_block(body)),
        Stmt::Match {
            subject,
            cases,
            otherwise,
            is_switch,
        } => {
            let keyword = if *is_switch { "switch" } else { "match" };
            let cases = show_cases(cases, otherwise.as_ref());
            format!("{keyword} {} {{{cases}}}", show(subject))
        }
        Stmt::DoWhile { body, condition } => {
            format!("do {} while {}", show_block(body), show(condition))
        }
        Stmt::Labeled { label, statement } => format!("{}: {}", label.text, show_stmt(statement)),
        Stmt::LoopElse {
            statement,
            otherwise,
        } => format!("{} else {}", show_stmt(statement), show_block(otherwise)),
        Stmt::Throw { error, .. } => format!("throw {}", show(error)),
        Stmt::Try {
            body,
            handlers,
            last,
        } => {
            let mut text = format!("try {}", show_block(body));
            for handler in handlers {
                text += " catch ";
                if let Some(ty) = &handler.ty {
                    text += &format!("{ty} as ");
                }
                if let Some(name) = &handler.name {
                    text += &format!("{} ", name.text);
                }
                text += &show_block(&handler.body);
            }
            if let Some(last) = last {
                text += &format!(" finally {}", show_block(last));
            }
            text
        }
        Stmt::Unsafe(body) => format!("unsafe {}", show_block(body)),
        Stmt::Defer(body) => format!("defer {}", show_block(body)),
        Stmt::Lock { name, shared, body } => {
            format!(
                "lock {} in {} {}",
                name.text,
                show(shared),
                show_block(body)
            )
        }
        Stmt::Break(_, None) => "break".to_string(),
        Stmt::Break(_, Some(label)) => format!("break {}", label.text),
        Stmt::Continue(_, None) => "continue".to_string(),
        Stmt::Continue(_, Some(label)) => format!("continue {}", label.text),
    }
}

fn body(statements: &str) -> Vec<String> {
    let program = parse(&format!("fn main() {{\n{statements}\n}}")).unwrap();
    program.functions[0]
        .body
        .statements
        .iter()
        .map(show_stmt)
        .collect()
}

#[test]
fn parses_the_hello_world_example() {
    let program = parse_high(include_str!("../../../examples/hello.imud")).unwrap();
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
        show_stmt(&program.functions[0].body.statements[0]),
        "println[\"Hello, Isimud!\"]"
    );
}

#[test]
fn parses_imports() {
    let program = parse(
        "import std.io\nimport a as b; import a.b.{\n  c,\n  d,\n}\nfn main() {}\npublic fn f() {}",
    )
    .unwrap();
    let imports: Vec<_> = program
        .imports
        .iter()
        .map(|import| {
            let names = match &import.kind {
                ImportKind::Module { name } => name.text.clone(),
                ImportKind::Items(names) => {
                    let names: Vec<_> = names.iter().map(|name| name.text.as_str()).collect();
                    format!("{{{}}}", names.join(" "))
                }
            };
            format!("{} {names}", import.path)
        })
        .collect();
    assert_eq!(imports, ["std.io io", "a b", "a.b {c d}"]);
    let is_public: Vec<_> = program.functions.iter().map(|f| f.is_public).collect();
    assert_eq!(is_public, [false, true]);
}

#[test]
fn a_line_break_ends_a_path() {
    for (text, found) in [
        ("namespace a\n.b", "`.`"),
        ("import a\n.b", "`.`"),
        ("import a\n.{b}", "`.`"),
        ("import a\nas b", "`as`"),
    ] {
        assert_eq!(
            errors(&format!("{text}\nfn main() {{}}")),
            [format!("expected a function or type, found {found}")],
            "{text}"
        );
    }
}

#[test]
fn calls_to_modules_are_qualified_by_one_name() {
    assert_eq!(body("1 + m.f(2, m.g()) * 3"), ["(+ 1 (* m.f[2 m.g[]] 3))"]);
    let errors_of = |text: &str| errors(&format!("fn main() {{ {text} }}"));
    assert_eq!(body("a.b.c.d(1); f().g()"), ["(a.b.c).d[1]", "(f[]).g[]"]);
    assert_eq!(errors_of("a.1()"), ["expected a name, found an integer"]);
    assert_eq!(
        errors("import a.{}\nfn main() {}"),
        ["expected a function or type name, found `}`"]
    );
    assert_eq!(
        errors("public import a\nfn main() {}"),
        ["expected `fn`, found `import`"]
    );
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
            "pointers exist only in low-level files",
            "expected a function name, found `(`",
            "expected an expression, found `}`",
        ]
    );
}

#[test]
fn unimplemented_features_say_so_once() {
    assert_eq!(
        errors("macro A {\n fn x() {}\n}\nfn main() {\n const a = 1\n defer {\n b()\n }\n}"),
        [
            "`macro` is not supported yet",
            "a constant goes outside functions, or in a type",
            "`defer` exists only in low-level files",
        ]
    );
}

#[test]
fn unclosed_block_points_at_its_opening_brace() {
    let errors = parse("fn main() {\n f()\n").unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].message, "this block is never closed");
    assert_eq!(errors[0].span.start, 10);
}

/// Runs a test with the stack that `parse` asks for, which test threads lack.
fn with_large_stack<T: Send + 'static>(run: impl FnOnce() -> T + Send + 'static) -> T {
    let thread = std::thread::Builder::new().stack_size(8 << 20);
    thread.spawn(run).unwrap().join().unwrap()
}

#[test]
fn extreme_nesting_is_an_error_not_a_crash() {
    let too_deep = ["expression is too complex"];
    let n = 100_000;
    let parens = format!("fn main() {{ {}1{} }}", "(".repeat(n), ")".repeat(n));
    assert_eq!(with_large_stack(move || errors(&parens)), too_deep);
    let signs = format!("fn main() {{ {}1 }}", "-".repeat(n));
    assert_eq!(with_large_stack(move || errors(&signs)), too_deep);
    assert_eq!(
        errors(&format!("fn main() {{ 1{} }}", " + 1".repeat(n))),
        too_deep
    );
}

#[test]
fn never_panics_on_damaged_input() {
    let text = include_str!("../../../examples/high/expressions.imud");
    let tokens = isimud_lexer::lex_at(text, Level::Medium).tokens;
    let (eof, rest) = tokens.split_last().unwrap();
    for i in 0..rest.len() {
        let mut cut = rest[..i].to_vec();
        cut.push(eof.clone());
        let _ = isimud_parser::parse(&cut, Level::Medium);

        let mut without_one = tokens.clone();
        without_one.remove(i);
        let _ = isimud_parser::parse(&without_one, Level::Medium);
    }
}

#[test]
fn parses_declarations_assignments_and_returns() {
    assert_eq!(
        body("let a = 1\nvar b: int = a +\n2; b = 3\nreturn b\nreturn\nf()"),
        [
            "let a = 1",
            "var b: int = (+ a 2)",
            "b = 3",
            "return b",
            "return",
            "f[]"
        ]
    );
}

#[test]
fn parses_parameters_and_results() {
    let program = parse("fn string f(a: int, b: bool,) { return a }\nfn g(\n) {}").unwrap();
    let f = &program.functions[0];
    let params: Vec<_> = f
        .params
        .iter()
        .map(|p| {
            (
                p.name.text.as_str(),
                p.ty.as_ref().unwrap().name.text.as_str(),
            )
        })
        .collect();
    assert_eq!(params, [("a", "int"), ("b", "bool")]);
    assert_eq!(f.result.as_ref().unwrap().to_string(), "string");
    assert!(program.functions[1].params.is_empty() && program.functions[1].result.is_none());
}

#[test]
fn malformed_statements_and_signatures_are_explained() {
    assert_eq!(
        errors(
            "fn f(a) {}\nfn g(a: int b: int) {}\nfn main() {\nlet = 1\nvar x\n1 = 2\nf() = 2\n(a) = 3\n}"
        ),
        [
            "expected `:`, found `)`",
            "expected `,` or `)`, found name `b`",
            "expected a variable name, found `=`",
            "expected `=`, found an integer",
            "only a variable or a part of it can be assigned to",
            "only a variable or a part of it can be assigned to",
            "only a variable or a part of it can be assigned to",
        ]
    );
}

#[test]
fn parses_control_flow() {
    assert_eq!(
        body(
            "if a { f() }\nelse if b\n{ }\nelse { g(); h() }\nwhile a < 1 { continue }\nloop { break }"
        ),
        [
            "if a {f[]} else if b {} else {g[]; h[]}",
            "while (< a 1) {continue}",
            "loop {break}"
        ]
    );
}

#[test]
fn an_error_in_control_flow_does_not_spread() {
    assert_eq!(
        errors(
            "fn main() {\nif {\na()\n}\nelse {\nb()\n}\nwhile a { * }\nelse {}\nif a { b() } c()\n}"
        ),
        [
            "expected an expression, found `{`",
            "pointers exist only in low-level files",
            "only high-level files have an `else` after a loop",
            "expected a line break or `;`, found name `c`",
        ]
    );
}

#[test]
fn only_the_innermost_unclosed_block_is_reported() {
    let errors = parse("fn main() {\nif a {\nloop {\nb()\n").unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].span.start, 24);
}

#[test]
fn a_missing_brace_before_else_is_one_error() {
    assert_eq!(
        errors("fn main() {\nif a {\nb()\nelse if c {\nd()\nelse { e() }\n}\nfn f() {}"),
        ["expected `}` before `else`", "expected `}` before `else`"]
    );
}

#[test]
fn parses_for_and_compound_assignment() {
    assert_eq!(
        body(
            "for i in 0..n + 1 { a += i * 2 }\nfor i in f(1)..=9 {}\nfor i in a.b {}\na -= 1; a *= 1; a /= 1; a %= 1"
        ),
        [
            "for i in 0..(+ n 1) {a += (* i 2)}",
            "for i in f[1]..=9 {}",
            "for i in a.b {}",
            "a -= 1",
            "a *= 1",
            "a /= 1",
            "a %= 1",
        ]
    );
    assert_eq!(
        errors("fn main() {\nfor i 0..5 {}\nf() += 1\nlet r = 0..5\n}"),
        [
            "expected `in`, found an integer",
            "only a variable or a part of it can be assigned to",
            "expected a line break or `;`, found `..`",
        ]
    );
}

#[test]
fn each_bound_of_a_range_has_its_own_operator_limit() {
    let sum = format!("1{}", " + 1".repeat(600));
    assert!(parse(&format!("fn main() {{ for i in {sum}..{sum} {{}} }}")).is_ok());
}

#[test]
fn interpolated_strings_hold_whole_expressions() {
    let program = parse(r#"fn main() { f("a{1 + 2 * 3}{"<{x}>"}b" + "c") }"#).unwrap();
    let Stmt::Expr(expr) = &program.functions[0].body.statements[0] else {
        panic!("{program:?}");
    };
    assert_eq!(
        show(expr),
        r#"f[(+ (join "a" (+ 1 (* 2 3)) (join "<" x ">") "b") "c")]"#
    );
    assert_eq!(expr.span.end, 45);
}

#[test]
fn bad_interpolations_are_reported() {
    let in_main = |text: &str| errors(&format!("fn main() {{ println({text}) }}"));
    assert_eq!(in_main(r#""{}""#), ["expected an expression, found `}`"]);
    assert_eq!(in_main(r#""{a b}""#), ["expected `}`, found name `b`"]);
    assert_eq!(in_main(r#""{a:2}""#), ["expected `}`, found `:`"]);
    let nested = format!("{}1{}", "\"{".repeat(5000), "}\"".repeat(5000));
    let found = with_large_stack(move || in_main(&nested));
    assert_eq!(found, ["expression is too complex"]);
}

#[test]
fn parses_structs() {
    let program = parse(
        "struct A { x: int, public y: m.B; z: C\n  w: D, }\npublic struct E {\n  a: int\n}\nfn main() {}",
    )
    .unwrap();
    let structs: Vec<_> = program
        .structs
        .iter()
        .map(|s| {
            let fields: Vec<_> = s
                .fields
                .iter()
                .map(|f| {
                    (
                        f.access == Access::Public,
                        format!("{}: {}", f.name.text, f.ty),
                    )
                })
                .collect();
            (s.is_public, s.name.text.clone(), fields)
        })
        .collect();
    let field = |text: &str| (false, text.to_string());
    assert_eq!(
        structs,
        [
            (
                false,
                "A".to_string(),
                vec![
                    field("x: int"),
                    (true, "y: m.B".to_string()),
                    field("z: C"),
                    field("w: D")
                ]
            ),
            (true, "E".to_string(), vec![field("a: int")]),
        ]
    );
    assert_eq!(
        errors("struct A { x: int y: int }\nstruct { x: int }\nstruct B { fn }\nfn main() {}"),
        [
            "expected a line break or `,`, found name `y`",
            "expected a struct name, found `{`",
            "expected a function name, found `}`",
        ]
    );
}

#[test]
fn fields_bind_tighter_than_operators() {
    assert_eq!(body("-a.b.c * f(1).d"), ["(* (- a.b.c) f[1].d)"]);
    assert_eq!(body("P(x: 1, y: a.b).x"), ["P[x: 1 y: a.b].x"]);
    assert_eq!(body("a.b.c += 1\na.b = 2"), ["a.b.c += 1", "a.b = 2"]);
    let chain = format!("fn main() {{ a{} }}", ".b".repeat(5000));
    assert_eq!(errors(&chain), ["expression is too complex"]);
    assert_eq!(
        errors("fn main() { f().a = 1 }"),
        ["only a variable or a part of it can be assigned to"]
    );
}

#[test]
fn parses_enums() {
    let program = parse(
        "enum A { One, Two(x: int, y: m.B); Three\n Four(a: A,) }\npublic enum B {\n X\n}\nfn main() {}",
    )
    .unwrap();
    let enums: Vec<_> = program
        .enums
        .iter()
        .map(|e| {
            let variants: Vec<_> = e
                .variants
                .iter()
                .map(|v| {
                    let values = v
                        .values
                        .iter()
                        .map(|p| format!("{}: {}", p.name.text, p.ty));
                    format!("{}({})", v.name.text, values.collect::<Vec<_>>().join(", "))
                })
                .collect();
            (e.is_public, e.name.text.as_str(), variants.join(" "))
        })
        .collect();
    assert_eq!(
        enums,
        [
            (
                false,
                "A",
                "One() Two(x: int, y: m.B) Three() Four(a: A)".to_string()
            ),
            (true, "B", "X()".to_string()),
        ]
    );
    assert_eq!(
        errors("enum A { x: int }\nenum { X }\nenum B { X() }\nfn main() {}"),
        [
            "expected a line break or `,`, found `:`",
            "expected an enum name, found `{`",
            "expected a value name, found `)`",
        ]
    );
}

#[test]
fn parses_match() {
    assert_eq!(
        body(
            "match a.b {\n A => f()\n B(x, _), C => { g(); h() }, -1, \"s\" => x = 1\n true =>\n return 2; else => {}\n}"
        ),
        [
            "match a.b {A => {f[]}; B(x _), C => {g[]; h[]}; (- 1), \"s\" => {x = 1}; true => {return 2}; else => {}}"
        ]
    );
    assert_eq!(
        body("match a { else => match b { } }"),
        ["match a {else => {match b {}}}"]
    );
}

#[test]
fn malformed_matches_are_explained() {
    assert_eq!(
        errors(
            "fn main() {
            match a { A => f() B => g() }
            match a { A -> f() }
            match a { Shape.A => f() }
            match a { else => f(); B => g() }
            match a { A(1) => f() }
            match a {
                A => (
                B => g()
            }
            match a { A => f()
        }"
        ),
        [
            "expected a line break or `,`, found name `B`",
            "expected `=>`, found `->`",
            "the variants of a `match` are written without the name of the enum",
            "`else` must be the last case of a `match`",
            "expected a name, found an integer",
            "expected `)`, found `=>`",
            "this block is never closed",
        ]
    );
    let deep = format!("fn main() {{ {} }}", "match a { else => ".repeat(5000));
    let found = with_large_stack(move || errors(&deep));
    assert_eq!(found[0], "blocks are nested too deeply");
}

fn parse_high(text: &str) -> Result<Program, Vec<Diagnostic>> {
    let out = isimud_lexer::lex(text);
    assert_eq!(out.diagnostics, []);
    isimud_parser::parse(&out.tokens, out.level)
}

fn high_errors(text: &str) -> Vec<String> {
    let errors = parse_high(text).expect_err("expected a syntax error");
    errors.into_iter().map(|d| d.message).collect()
}

/// The statements of a high-level file outside its functions.
fn script(text: &str) -> Vec<String> {
    let program = parse_high(text).unwrap();
    let main = program.functions.last().unwrap();
    assert!(main.is_script);
    assert_eq!(main.name.text, "main");
    main.body.statements.iter().map(show_stmt).collect()
}

#[test]
fn global_is_a_word_like_others_where_it_names_nothing() {
    let shown = script("global = 1\nglobal a, b\nglobal\nprint(1)");
    assert_eq!(shown[..3], ["global = 1", "(global a b)", "global"]);
}

#[test]
fn both_ways_of_writing_give_the_same_tree() {
    let high = "\
x = 1
if x == 1 and not x > 2:
    f(x)
elif x < 0 or g():
    y = -x
    pass
else:
    pass
while h(): break
for i in 0..=3:
    continue
loop:
    if a: return
    match b.c:
        A: f()
        B(p, _), C:
            f()
            g()
        -1, \"s\": z.w += 1
        else: pass
";
    let medium = "
x = 1
if x == 1 && !(x > 2) {
    f(x)
} else if x < 0 || g() {
    y = -x
} else {
}
while h() { break }
for i in 0..=3 {
    continue
}
loop {
    if a { return }
    match b.c {
        A => f()
        B(p, _), C => {
            f()
            g()
        }
        -1, \"s\" => z.w += 1
        else => {}
    }
}
";
    assert_eq!(script(high), body(medium));
}

#[test]
fn high_level_files_hold_declarations_and_statements() {
    let program = parse_high(
        "namespace a.b\nimport c.{\n  d,\n  e\n}\n
struct P:
    public x: int
    y: m.T

public enum E:
    A
    B(x: int,
        y: int), C

public fn f(a: int) -> int:
    return a

x: u8 = 1; f(x)
",
    )
    .unwrap();
    assert_eq!(program.level, Level::High);
    assert_eq!(program.imports.len(), 1);
    assert_eq!(program.structs[0].fields.len(), 2);
    assert_eq!(program.enums[0].variants.len(), 3);
    let names: Vec<_> = program
        .functions
        .iter()
        .map(|f| (f.name.text.as_str(), f.is_script))
        .collect();
    assert_eq!(names, [("f", false), ("main", true)]);
    assert_eq!(program.functions[1].body.statements.len(), 2);
}

#[test]
fn not_binds_looser_than_comparisons_only_in_high_level_files() {
    assert_eq!(script("not a == b and c"), ["(&& (! (== a b)) c)"]);
    assert_eq!(
        high_errors("a == not b"),
        ["expected an expression, found `not`"]
    );
    let deep = "not ".repeat(5000) + "a";
    let found = with_large_stack(move || high_errors(&deep));
    assert_eq!(found, ["expression is too complex"]);
}

#[test]
fn layout_mistakes_are_explained() {
    let first = |text: &str| high_errors(text)[0].clone();
    assert_eq!(first("if a:\nb()"), "expected an indented block");
    assert_eq!(first("if a:"), "expected an indented block");
    assert_eq!(first("a()\n  b()"), "unexpected indentation");
    assert_eq!(first("  a()"), "unexpected indentation");
    assert_eq!(first("if a\n  b()"), "expected `:`, found an indented line");
    assert_eq!(
        first("if a: if b: c()"),
        "a block on the same line can only hold simple statements"
    );
    assert_eq!(
        first("if a:\n  b()\nelse if c:\n  d()"),
        "`else if` is written `elif` in high-level files"
    );
    assert_eq!(
        first("let a = 1"),
        "variables are declared by giving them a value in high-level files"
    );
    assert_eq!(
        first("x = a +\n  b"),
        "expected an expression, found an indented line"
    );
    assert_eq!(
        first("fn main():\n  a()\nb()"),
        "statements outside functions already are the `main` of this file"
    );
    assert_eq!(
        first("a()\nlevelDefine: medium"),
        "the level must be the first line of the file"
    );
    let def = parse_high("def f():\n  pass").unwrap_err();
    assert_eq!(
        def[0].help.as_deref(),
        Some("functions are declared with `fn`")
    );
    // Each mistake is reported once.
    assert_eq!(
        high_errors("if a b:\n  c()\n  d(\nfn f(x y):\n  y()\nz = = 1\nw()\n}\ne() e()"),
        [
            "expected `:`, found name `b`",
            "expected `:`, found name `y`",
            "expected an expression, found `=`",
            "expected an expression, found `}`",
            "expected a line break or `;`, found name `e`",
        ]
    );
}

#[test]
fn braces_without_a_level_are_reported_once() {
    let text = "fn main() {\n    let a = 1\n    println(a)\n}\nfn f() { let b = 2 }\n";
    let errors = parse_high(text).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "blocks are written with `:` and indentation in high-level files"
    );
    assert_eq!(
        errors[0].help.as_deref(),
        Some("to use braces, make `levelDefine: medium` the first line")
    );
}

#[test]
fn broken_high_level_files_never_crash_the_parser() {
    let text = "import a.{b}\nstruct S:\n  x: int\nenum E:\n  A(x: int)\nfn f(a: int) -> int:\n  \
                match a:\n    A(x), B: return 1\n    else:\n      pass\n  if a: b()\n  elif not c:\n    d = \"{e}\"\n  \
                else: pass\nx: int = 1\nfor i in 0..2:\n  loop: break\n";
    parse_high(text).unwrap();
    let tokens = isimud_lexer::lex(text).tokens;
    let (eof, rest) = tokens.split_last().unwrap();
    for i in 0..rest.len() {
        let mut cut = rest[..i].to_vec();
        cut.push(eof.clone());
        let _ = isimud_parser::parse(&cut, Level::High);
        for j in 0..rest.len() {
            let mut changed = tokens.clone();
            changed[i].kind = tokens[j].kind.clone();
            let _ = isimud_parser::parse(&changed, Level::High);
        }
        let mut without_one = tokens.clone();
        without_one.remove(i);
        let _ = isimud_parser::parse(&without_one, Level::High);
    }
}

#[test]
fn deep_high_level_blocks_are_an_error() {
    let mut text = String::new();
    for depth in 0..300 {
        text += &format!("{}if a:\n", " ".repeat(depth));
    }
    text += &" ".repeat(300);
    text += "b()\n";
    let found = with_large_stack(move || high_errors(&text));
    assert_eq!(found[0], "blocks are nested too deeply");
}

#[test]
fn names_can_follow_any_convention() {
    let text =
        "snake_case = 1\ncamelCase = 2\nPascalCase = 3\nSCREAMING_CASE = snake_case + camelCase";
    assert_eq!(script(text).len(), 4);
    let program =
        parse_high("struct my_point:\n  XPos: int\nfn DoThis(some_value: my_point): pass").unwrap();
    assert_eq!(program.functions[0].name.text, "DoThis");
}

#[test]
fn only_high_level_parameters_can_leave_out_their_types() {
    let program = parse_high("fn f(a, b: int, c): pass").unwrap();
    let written: Vec<bool> = program.functions[0]
        .params
        .iter()
        .map(|p| p.ty.is_some())
        .collect();
    assert_eq!(written, [false, true, false]);
    let errors = parse_high("levelDefine: low\nfn f(a, b: int) { }").unwrap_err();
    assert_eq!(errors[0].message, "expected `:`, found `,`");
    let help = "parameters need a type, as in `a: i32`; only high-level files can leave it out";
    assert_eq!(errors[0].help.as_deref(), Some(help));
    assert!(parse_high("enum E:\n  A(x)").is_err());
}

#[test]
fn parses_lists_and_indexes() {
    assert_eq!(
        body("[1, [2,], []][0].x[i + 1]"),
        ["(([1 [2] []])[0].x)[(+ i 1)]"]
    );
    // A line break ends an expression, but not inside brackets.
    assert_eq!(body("a\n[1]"), ["a", "[1]"]);
    assert_eq!(body("a[\n1\n]"), ["(a)[1]"]);
    let deep = format!(
        "let a: {}int{} = b",
        "list[".repeat(100_000),
        "]".repeat(100_000)
    );
    assert!(!with_large_stack(move || errors(&deep)).is_empty());
}

#[test]
fn parses_error_handling() {
    assert_eq!(
        body("try { f() } catch e { throw e }\ntry { }\ncatch { }"),
        ["try {f[]} catch e {throw e}", "try {} catch {}"]
    );
    assert_eq!(
        script("try:\n    f()\nexcept e:\n    raise e\ntry: f()\nexcept: pass"),
        ["try {f[]} catch e {throw e}", "try {f[]} catch {}"]
    );
    assert_eq!(
        body("try { f() } catch e { g() } finally { h() }\ntry { }\nfinally { }"),
        ["try {f[]} catch e {g[]} finally {h[]}", "try {} finally {}"]
    );
    assert_eq!(
        script("try: f()\nexcept: g()\nfinally:\n    h()\ntry: f()\nfinally: pass"),
        [
            "try {f[]} catch {g[]} finally {h[]}",
            "try {f[]} finally {}"
        ]
    );
    let program = parse("fn int f() throws { }\nfn g() throws { }\nfn h() { }").unwrap();
    let throws: Vec<_> = program.functions.iter().map(|f| f.throws).collect();
    assert_eq!(throws, [true, true, false]);
    assert_eq!(
        errors("fn main() { try { f(); finally { } }"),
        ["expected `}` before `finally`"]
    );
    assert_eq!(
        errors("fn main() { try { } }"),
        ["expected `catch` after the block of `try`, found `}`"]
    );
    assert_eq!(
        high_errors("try: f()\nprintln(1)"),
        ["expected `except` after the block of `try`, found name `println`"]
    );
    assert_eq!(
        script("try: f()\nexcept m.Error as e: pass\nexcept Error: pass\nexcept: pass"),
        ["try {f[]} catch m.Error as e {} catch Error {} catch {}"]
    );
    assert_eq!(
        high_errors("try: f()\nexcept Error as: pass"),
        ["expected a name for the error, found `:`"]
    );
    assert_eq!(
        high_errors("fn f() throws: pass"),
        ["high-level functions do not declare that they can fail"]
    );
}

#[test]
fn deep_try_blocks_are_an_error() {
    let mut text = String::new();
    for depth in 0..300 {
        text += &format!("{}try:\n", " ".repeat(depth));
    }
    text += &" ".repeat(300);
    text += "b()\n";
    let found = with_large_stack(move || high_errors(&text));
    assert_eq!(found[0], "blocks are nested too deeply");
}

#[test]
fn slices_have_optional_ends() {
    for (text, shown) in [
        ("a[1..2]", "(a)[1..2]"),
        ("a[1..]", "(a)[1..]"),
        ("a[..2]", "(a)[..2]"),
        ("a[..]", "(a)[..]"),
        ("a[1 + 1..b][0]", "((a)[(+ 1 1)..b])[0]"),
    ] {
        assert_eq!(body(text), [shown], "{text}");
    }
}

#[test]
fn low_files_convert_with_as_and_parse() {
    let shown = |text: &str| {
        let out = isimud_lexer::lex(&format!("levelDefine: low\nfn main() {{ {text} }}"));
        assert_eq!(out.diagnostics, []);
        let program = isimud_parser::parse(&out.tokens, out.level)?;
        Ok::<_, Vec<Diagnostic>>(show_stmt(&program.functions[0].body.statements[0]))
    };
    for (text, wanted) in [
        ("a as u8;", "(a as u8)"),
        ("-a as i32 * b as i32;", "(* ((- a) as i32) (b as i32))"),
        ("a as i64 as u8 < b;", "(< ((a as i64) as u8) b)"),
        ("text.parse::<i32>();", "text.parse::<i32>()"),
        ("f().parse::<f64>() + 1.0;", "(+ f[].parse::<f64>() 1.0)"),
    ] {
        assert_eq!(shown(text).unwrap(), wanted, "{text}");
    }
    // The other levels call the type instead.
    let found = errors("fn main() { let a = b as u8 }");
    assert_eq!(found, ["`as` converts numbers only at the low level"]);
}

#[test]
fn the_type_of_a_result_goes_where_the_level_writes_it() {
    let help = |text: &str| {
        let errors = parse(text).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        (errors[0].message.clone(), errors[0].help.clone().unwrap())
    };
    for level in ["medium", "low"] {
        let start = format!("levelDefine: {level}\n");
        let program = parse(&format!(
            "{start}fn m.P a() {{ }}\nfn list[int] b() throws {{ }}\nfn c() {{ }}"
        ))
        .unwrap();
        let results: Vec<_> = program
            .functions
            .iter()
            .map(|f| f.result.as_ref().map(TypeRef::to_string))
            .collect();
        assert_eq!(
            results,
            [Some("m.P".into()), Some("list[int]".into()), None]
        );
        assert_eq!(
            help(&format!("{start}fn f() -> list[u8] {{ }}")),
            (
                "the type of the result goes before the name of the function".into(),
                "write `fn list[u8] f(...)`".into()
            )
        );
    }
    parse("levelDefine: high\nfn f() -> int: return 1").unwrap();
    assert_eq!(
        help("levelDefine: high\nfn int f(): return 1"),
        (
            "high-level files write the type of the result after the parameters".into(),
            "write `fn f(...) -> int`".into()
        )
    );
}

#[test]
fn declarations_are_private_unless_public() {
    let program = parse(
        "public struct A { private x: int, public y: int, z: int }\nprivate enum B { C }\n\
         private fn f() { }\npublic fn g() { }\nfn h() { }",
    )
    .unwrap();
    let fields: Vec<_> = program.structs[0]
        .fields
        .iter()
        .map(|f| f.access == Access::Public)
        .collect();
    assert_eq!(fields, [false, true, false]);
    assert!(program.structs[0].is_public && !program.enums[0].is_public);
    let functions: Vec<_> = program.functions.iter().map(|f| f.is_public).collect();
    assert_eq!(functions, [false, true, false]);
    assert_eq!(
        errors("public private fn f() { }"),
        ["a declaration is either `public` or `private`, written once"]
    );
}

#[test]
fn pointers_are_only_for_the_low_level() {
    let low = |text: &str| parse(&format!("levelDefine: low\nfn main() {{ {text} }}"));
    let value = |text: &str| {
        let program = low(text).unwrap();
        match &program.functions[0].body.statements[0] {
            Stmt::Expr(value) => show(value),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(value("f(*p.x + -*q[1])"), "f[(+ (* p.x) (- (* (q)[1])))]");
    assert_eq!(
        value("f(&a.b == null, a && *b)"),
        "f[(== (& a.b) null) (&& a (* b))]"
    );
    let program = low("let p: **m.Point = null").unwrap();
    let Stmt::Let { ty: Some(ty), .. } = &program.functions[0].body.statements[0] else {
        panic!("a variable was expected");
    };
    assert_eq!(ty.to_string(), "**m.Point");
    let program =
        low("*p = 1; (*p).x = 1; **p += 1; p.x[1] = 2; *p[1].x = 1; defer unsafe { f() }");
    let program = program.unwrap();
    let statements = &program.functions[0].body.statements;
    let shown: Vec<_> = statements.iter().map(show_stmt).collect();
    assert_eq!(
        shown,
        [
            "(*p) = 1",
            "(*p).x = 1",
            "(*(*p)) += 1",
            "p.x[1] = 2",
            "(*p[1].x) = 1",
            "defer {unsafe {f[]}}",
        ]
    );
    assert!(low("f(1).x = 1").is_err());

    for (text, message) in [
        ("let a: *u8 = 1", "pointers exist only in low-level files"),
        ("f(&a)", "pointers exist only in low-level files"),
        ("*a = 1", "pointers exist only in low-level files"),
        ("unsafe { }", "`unsafe` exists only in low-level files"),
        ("defer f()", "`defer` exists only in low-level files"),
    ] {
        assert_eq!(
            errors(&format!("fn main() {{ {text} }}")),
            [message],
            "{text}"
        );
    }
}

#[test]
fn owners_and_loans_are_only_types() {
    let written = |start: &str, ty: &str| {
        let text = format!("levelDefine: low\n{start}fn {ty} f(a: {ty}) {{ let b: {ty} = a; }}");
        let program = parse(&text).unwrap();
        let function = &program.functions[0];
        let shown = function.result.as_ref().unwrap().to_string();
        assert_eq!(function.params[0].ty.as_ref().unwrap().to_string(), shown);
        let Stmt::Let { ty: Some(ty), .. } = &function.body.statements[0] else {
            panic!("a variable was expected");
        };
        assert_eq!(ty.to_string(), shown);
        shown
    };
    for ty in [
        "own *T",
        "own []i32",
        "ref *m.T",
        "ref var *T",
        "ref []i32",
        "ref var []own *T",
        "own **T",
    ] {
        assert_eq!(written("", ty), ty);
        assert_eq!(written("import language.portuguese\n", ty), ty);
    }
    assert_eq!(written("import language.portuguese\n", "dono *T"), "own *T");
    assert_eq!(
        written("import language.spanish\n", "propio []T"),
        "own []T"
    );

    // Names, even of types.
    let text = "levelDefine: low\nfn own ref(own: own, ref: i32) { let a: i32 = own * ref; own[0] = ref; }";
    assert!(parse(text).is_ok());
    assert!(parse("levelDefine: low\nfn dono *T f() { }").is_err());

    let message = "owners and loans exist only in low-level files";
    assert_eq!(errors("fn f(a: own []int) { }"), [message]);
    let message = "a pointer cannot lead to an owner or a loan";
    assert_eq!(errors("levelDefine: low\nfn f(a: *own *T) { }"), [message]);
}

#[test]
fn functions_can_be_unsafe_and_take_types() {
    let program = parse("levelDefine: low\npublic unsafe fn i32 f() { }\nunsafe fn g() { }\nfn main() { h(m.a::<*u8>(1), b::<u8>()) }").unwrap();
    let is_unsafe: Vec<_> = program.functions.iter().map(|f| f.is_unsafe).collect();
    assert_eq!(is_unsafe, [true, true, false]);
    let Stmt::Expr(Expr {
        kind: ExprKind::Call { args, .. },
        ..
    }) = &program.functions[2].body.statements[0]
    else {
        panic!("a call was expected");
    };
    let types: Vec<_> = args
        .iter()
        .map(|arg| match &arg.value.kind {
            ExprKind::Call { types, .. } => types[0].to_string(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(types, ["*u8", "u8"]);
    assert_eq!(
        errors("unsafe fn f() { }"),
        ["`unsafe` exists only in low-level files"]
    );
}

#[test]
fn tuples_need_parentheses_only_below_the_high_level() {
    assert_eq!(
        script("a, b = f()\nt = 1, 2\nu = (1, (2, 3))\nv = (1)"),
        [
            "a = #0 & b = #1 from f[]",
            "t = (1, 2)",
            "u = (1, (2, 3))",
            "v = 1",
        ]
    );
    assert_eq!(
        high_errors("t = (1,)\nu = ()"),
        [
            "a tuple has from 2 to 16 values",
            "expected an expression, found `)`",
        ]
    );
    assert_eq!(
        errors("fn main() { let (a) = f()\n a, b = b, a }"),
        [
            "a tuple has from 2 to 16 values",
            "several variables get values at once only in high-level files",
        ]
    );
}

#[test]
fn async_and_await_bind_tighter_than_operators() {
    for (text, shown) in [
        ("await a + await b", "(+ (await a) (await b))"),
        ("await async f(1)", "(await (async f[1]))"),
        ("async a.b(1)", "(async a.b[1])"),
        ("-await a", "(- (await a))"),
    ] {
        assert_eq!(body(text), [shown], "{text}");
    }
}

#[test]
fn lock_is_a_word_only_before_a_name_and_in() {
    assert_eq!(
        body("lock n in total { n = 1 }; lock = 2; lock(n)"),
        ["lock n in total {n = 1}", "lock = 2", "lock[n]"]
    );
}

#[test]
fn words_of_switch_and_do_are_names_elsewhere() {
    let text = "switch(x)\nswitch (x) { case 1, 2..=4 if x > 1: break; default: f(); }\n\
                default: for i in 0..2 { break default }\n\
                do { case = 1; } while do < 2\nlet y = match x { 1 => 2, else => 3 } + 1";
    let shown = body(text);
    assert_eq!(shown.len(), 5, "{shown:?}");
    assert_eq!(shown[0], "switch[x]");
    assert_eq!(
        shown[1],
        "switch x {1, 2..=4 if (> x 1) => {}; else => {f[]}}"
    );
    assert!(shown[2].starts_with("default: for i"), "{shown:?}");
    assert!(shown[2].contains("break default"), "{shown:?}");
    assert!(shown[3].ends_with("while (< do 2)"), "{shown:?}");
    assert!(
        shown[4].contains("(match x {1 => {2}; else => {3}})"),
        "{shown:?}"
    );
}

#[test]
fn a_file_can_end_anywhere() {
    let mut texts = vec![
        "levelDefine: low\nfn main() { switch 1 { case 1".to_string(),
        "levelDefine: medium\nfn main() { for a: i32 = 0, b: i32 = 1; a < b; a++ { } }".to_string(),
    ];
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    let mut paths = vec![std::path::PathBuf::from(examples)];
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(path).unwrap();
            paths.extend(entries.map(|entry| entry.unwrap().path()));
        } else if path
            .extension()
            .is_some_and(|extension| extension == "isimud")
        {
            texts.push(std::fs::read_to_string(path).unwrap());
        }
    }
    assert!(texts.len() > 10);
    std::thread::scope(|scope| {
        for text in &texts {
            scope.spawn(move || {
                for token in isimud_lexer::lex(text).tokens {
                    let start = &text[..token.span.end];
                    let out = isimud_lexer::lex(start);
                    let result = std::panic::catch_unwind(|| {
                        let _ = isimud_parser::parse(&out.tokens, out.level);
                    });
                    assert!(result.is_ok(), "the parser fails at the end of {start:?}");
                }
            });
        }
    });
}
