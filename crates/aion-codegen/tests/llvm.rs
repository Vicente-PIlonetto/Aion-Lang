//! Behaviour is covered by running real executables in `aion-cli`. These tests
//! cover only what an executable's output cannot show.

use aion_diagnostics::SourceFile;

fn generate(text: &str) -> String {
    let source = SourceFile::new("dir/a \"b\".aion", text);
    let lexed = aion_lexer::lex_at(text, aion_lexer::Level::Medium);
    let module = aion_sema::Module {
        name: "main".to_string(),
        program: aion_parser::parse(&lexed.tokens, lexed.level).unwrap(),
        imports: Vec::new(),
    };
    let program = aion_sema::check(&[module]).unwrap();
    aion_codegen::generate(&program, &[source], aion_codegen::Target::Host, None)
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
        ir.contains("define internal void @\"aion.printf\"()"),
        "{ir}"
    );
    assert!(ir.contains("@\"aion.a\\C3\\A7\\C3\\A3o\"()"), "{ir}");
}

#[test]
fn output_is_deterministic() {
    let text = "fn main() { println(1 + 2)\n println(\"a\") }";
    assert_eq!(generate(text), generate(text));
}
