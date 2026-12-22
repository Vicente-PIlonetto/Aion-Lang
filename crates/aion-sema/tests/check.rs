use aion_diagnostics::Diagnostic;
use aion_sema::hir::{ExprKind, FunctionId, Program, Type};

fn check(text: &str) -> Result<Program, Vec<Diagnostic>> {
    let out = aion_lexer::lex(text);
    assert_eq!(out.diagnostics, []);
    aion_sema::check(&aion_parser::parse(&out.tokens).unwrap())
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
    assert_eq!(program.main, FunctionId(0));
    let call = &program.functions[0].body[0];
    assert_eq!(call.kind, ExprKind::Call(FunctionId(1)));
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
        errors("fn main() {}\nfn a() {}\nfn a() {}\nfn print() {}"),
        [
            "function `a` is already defined",
            "`print` is a built-in function and cannot be redefined"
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
        errors_in_main("print()\nprint(1, 2)\nmain(1)"),
        [
            "`print` takes 1 argument, but 0 were given",
            "`print` takes 1 argument, but 2 were given",
            "`main` takes 0 arguments, but 1 was given",
        ]
    );
}

#[test]
fn print_rejects_void() {
    assert_eq!(
        errors_in_main("print(main())"),
        ["cannot print a value of type `void`"]
    );
}

#[test]
fn operators_check_their_operands() {
    assert_eq!(
        errors_in_main("1 + true\n!1\n-\"a\"\n1 && true\n1 == true\n\"a\" == \"b\"\ntrue < false"),
        [
            "operator `+` cannot be applied to `int` and `bool`",
            "operator `!` cannot be applied to `int`",
            "operator `-` cannot be applied to `string`",
            "operator `&&` cannot be applied to `int` and `bool`",
            "operator `==` cannot be applied to `int` and `bool`",
            "operator `==` cannot be applied to `string` and `string`",
            "operator `<` cannot be applied to `bool` and `bool`",
        ]
    );
}

#[test]
fn one_mistake_gives_one_error() {
    assert_eq!(errors_in_main("print(-(1 + x) * 2)"), ["unknown name `x`"]);
}

#[test]
fn integer_literals_must_fit() {
    let program = check("fn main() { -9223372036854775808 }").unwrap();
    assert_eq!(program.functions[0].body[0].kind, ExprKind::Int(i64::MIN));
    let too_large = ["integer literal does not fit in `int`"];
    assert_eq!(errors_in_main("9223372036854775808"), too_large);
    assert_eq!(errors_in_main("-9223372036854775809"), too_large);
}

#[test]
fn imports_are_rejected_until_modules_exist() {
    assert_eq!(
        errors("import std.io\nfn main() {}"),
        ["imports are not supported yet"]
    );
}
