//! Reserved words in Portuguese and Spanish.

use super::*;

fn run(test: &str, text: &str) -> Output {
    run_with_input(test, text, b"")
}

const PORTUGUESE: &str = r#"import std.math
import language.portuguese

estrutura Ponto:
    x: int
    e: int

enumeração Forma:
    Quadrado(lado: int)
    Vazia

classe Conta:
    privado saldo: int
    função init(self): self.saldo = 0
    público função deposite(self, valor: int):
        se valor <= 0: lance "valor inválido"
        self.saldo += valor
    função total(self): retorne self.saldo

função area(forma: Forma) -> int:
    escolha forma:
        Quadrado(lado): retorne lado * lado
        Vazia: retorne 0

funcao nome(n: int):
    se n < 0: retorne "negativo"
    senão se n == 0: retorne "zero"
    senao: retorne "positivo"

para n em [-1, 0, 1]: println(nome(n))
i = 0
enquanto verdadeiro:
    i += 1
    se i == 2 e não falso: continue
    se i > 3 ou falso: pare
    println("{i} {"par" se i % 2 == 0 senão "ímpar"}")
p = Ponto(x: 1, e: 2)
println(p.x + p.e)
println(math.E > 2.7)
println(area(Forma.Quadrado(3)))
conta = Conta()
tente:
    conta.deposite(5)
    conta.deposite(-1)
capture: println("erro")
finalmente: println(conta.total())
lista = [
    n
    para n em 0..6
    se n % 2 == 0
]
println(lista)
if true: println("english too")
"#;

#[test]
fn a_program_in_portuguese_runs() {
    let out = run("language_portuguese", PORTUGUESE);
    let expected =
        "negativo\nzero\npositivo\n1 ímpar\n3 ímpar\n3\ntrue\n9\nerro\n5\n[0, 2, 4]\nenglish too\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn a_program_in_spanish_runs() {
    let text = r#"import language.spanish

estructura Punto:
    x: int
    y: int

función signo(n: int):
    si n < 0: devuelve "negativo"
    sino si n == 0: devuelve "cero"
    sino: devuelve "positivo"

para n en [-1, 0, 1]: println(signo(n))
p = Punto(x: 1, y: 2)
sí = p.x == 1 y no (p.y == 1 o falso)
println(sí)
repite:
    rompe
"#;
    let out = run("language_spanish", text);
    let expected = "negativo\ncero\npositivo\ntrue\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn other_levels_have_the_words_too() {
    let text = r#"levelDefine: medium
import language.spanish;

función int doble(o: int) { devuelve o * 2; }

función main() {
    variable y = 1
    mientras y < 10 && verdadero {
        si y == 4 { rompe } sino si y == 1 { println("uno") } sino { println("otro") }
        y = doble(y)
    }
    println(y)
}
"#;
    let out = run("language_medium", text);
    assert_eq!(stdout(&out), "uno\notro\n4\n", "{}", stderr(&out));
}

#[test]
fn a_file_without_the_import_has_only_english_words() {
    let out = run(
        "language_none",
        "para = 1\ne = 2\nse = 3\nprintln(para + e + se)\n",
    );
    assert_eq!(stdout(&out), "6\n", "{}", stderr(&out));
}

#[test]
fn wrong_uses_of_the_import_are_errors() {
    let cases = [
        (
            "import language.french\n",
            "`language.portuguese` or `language.spanish`",
        ),
        (
            "println(1)\nimport language.spanish\n",
            "must be chosen before other code",
        ),
        (
            "import language.spanish\nimport language.portuguese\n",
            "already has a language",
        ),
        ("import language.spanish as es\n", "so it has no names"),
        ("import language.spanish\ny = 1\n", "a.aion:2:1"),
    ];
    for (index, (text, expected)) in cases.into_iter().enumerate() {
        let out = run(&format!("language_wrong_{index}"), text);
        assert!(!out.status.success(), "{text}");
        assert!(stderr(&out).contains(expected), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn the_formatter_adds_accents() {
    let dir = workdir("language_format");
    let text = "import language.portuguese\nfuncao f(n):\n  se n: retorne \"nao\"\n  senao   se nao n: retorne 1 # senao\n";
    let nice = "import language.portuguese\nfunção f(n):\n    se n: retorne \"nao\"\n    senão se não n: retorne 1 # senao\n";
    let out = aion_with_input(&dir, &["fmt", "--stdin"], text);
    assert_eq!(stdout(&out), nice, "{}", stderr(&out));
    let out = aion_with_input(&dir, &["fmt", "--stdin"], nice);
    assert_eq!(stdout(&out), nice);
    let out = aion_with_input(&dir, &["fmt", "--stdin"], PORTUGUESE);
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn the_examples_in_other_languages_work() {
    let out = aion(&repo_root(), &["run", "examples/languages/portuguese.aion"]);
    let expected = "Ana: aprovado\nBruno: em recuperação\nCarla: reprovado\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let out = aion(&repo_root(), &["run", "examples/languages/spanish.aion"]);
    let expected = "3\n5\n7\n11\n13\n17\n19\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn a_longer_path_is_a_module_of_the_program() {
    let module = "levelDefine: high\npublic fn two(): return 2\n";
    let main =
        "levelDefine: high\nimport language.portuguese.foo\nse = 1\nprintln(se + foo.two())\n";
    let files = [("language/portuguese/foo.aion", module), ("a.aion", main)];
    let out = with_files("language_module", &files, &["run", "a.aion"]);
    assert_eq!(stdout(&out), "3\n", "{}", stderr(&out));
    let out = run(
        "language_spaces",
        "import language . spanish\nsi verdadero: println(1)\n",
    );
    assert_eq!(stdout(&out), "1\n", "{}", stderr(&out));
}
