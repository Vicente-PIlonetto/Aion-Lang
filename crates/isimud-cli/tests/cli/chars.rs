//! `char`, one character by itself, which files at the medium and low levels have.

use super::*;

#[test]
fn chars_are_written_compared_and_kept() {
    let body = r#"let a = 'a'
let quote: char = '\''
println("{a} {quote} {'"'} {'\u{e9}'} {'ç'} {'😀'} {'{'}")
println("{"{a}-{'b'}"} {string(a) + "!"} {[a, '\n', '\'', '"', '\0', '\\']} {(a, 1)}")
println("{a == 'a'} {a != 'a'} {a < 'b'} {'é' > 'z'} {'\u{ffff}' < '😀'}")
var letters = ['c', 'é', 'a']
letters.append('b')
letters.sort()
println("{letters} {letters.contains('b')} {letters.find('é')} {letters == ['a', 'b', 'c', 'é']}")
var counts: map[char, int] = {}
for c in "abca".chars() { counts[c] = counts.get(c, 0) + 1 }
println("{counts} {counts['a']}")
let anything: any = 'x'
match anything { char as c => println("char {c}"), else => println("other") }
println(anything)"#;
    let expected = "a'\"éç😀{\na-b a! ['a', '\\n', '\\'', '\"', '\\0', '\\\\'] ('a', 1)\n\
                    true false true true true\n['a', 'b', 'c', 'é'] true 3 true\n\
                    {'a': 2, 'b': 1, 'c': 1} 2\nchar x\nx\n";
    // `println` puts spaces between its values.
    let expected = expected.replacen("a'\"éç😀{", "a ' \" é ç 😀 {", 1);
    assert_eq!(output_of("chars_all", body), expected);
}

#[test]
fn text_gives_its_chars() {
    let text = r#"fn bool is_digit(c: char) { return c >= '0' && c <= '9' }
fn main() {
    let text = "açaí 7😀"
    println("{text.chars()} {len(text.chars())} {"".chars()}")
    var digits = 0
    for c in text.chars() { if is_digit(c) { digits += 1 } }
    println(digits)
    for c in "oi" { println(c + "!") }
    for i, c in "xy".chars() { println("{i} {c}") }
    println(string.chars("ab"))
    let parts = text.chars()
    println("{parts[1]} {parts[0..2]}")
}
"#;
    let expected = "['a', 'ç', 'a', 'í', ' ', '7', '😀'] 7 []\n1\no!\ni!\n0 x\n1 y\n['a', 'b']\n\
                    ç ['a', 'ç']\n";
    assert_eq!(output_without_leaks("chars_text", text), expected);
}

#[test]
fn chars_become_numbers_and_back() {
    let body =
        "println(\"{int('a')} {u32('é')} {u8('z')} {char(97)} {char(u8(98))} {char(0x1F600)}\")
let code = 65
println(\"{char(code + 1)} {char(u32('a') + 1)}\")";
    let expected = "97 233 122 a b 😀\nB b\n";
    assert_eq!(output_of("chars_numbers", body), expected);

    let low = r#"levelDefine: low
import std.memory
struct Token { kind: char, at: u32 }
extern "C" { fn i32 toupper(c: i32); }
fn main() {
    let c: char = 'a'
    println("{c as u32} {'é' as i64} {98 as char}")
    var name: [char; 3] = ['a', 'b', 'c']
    name[1] = 'é'
    let first: *char = &name[0]
    unsafe { println("{name} {*(first + 1)} {len(name)}") }
    println("{memory.size_of::<char>()} {memory.size_of::<Token>()} {Token(kind: '+', at: 3)}")
    let many: own []char = memory.own::<char>(2)
    many[1] = 'z'
    println("{many[1]} {many[0] == '\0'}")
    unsafe { println(toupper(c as i32) as char) }
}
"#;
    let expected = "97 233 b\n['a', 'é', 'c'] é 3\n4 8 Token(kind: '+', at: 3)\nz true\nA\n";
    assert_eq!(output_of_program("chars_low", low), expected);
}

#[test]
fn numbers_that_are_no_char_stop_the_program() {
    for (index, value) in ["0xD800", "0xDFFF", "0x110000", "-1"].iter().enumerate() {
        let out = run_main(
            &format!("chars_panic_{index}"),
            &format!("var code = {value}\nprintln(char(code))"),
        );
        assert_eq!(out.status.code(), Some(101), "{value}: {}", stderr(&out));
        let expected = "panic: no `char` has this number at t.imud:3:";
        assert!(stderr(&out).starts_with(expected), "{}", stderr(&out));
    }
    let edges = "for code in [0xD7FF, 0xE000, 0x10FFFF] { println(int(char(code))) }";
    assert_eq!(output_of("chars_edges", edges), "55295\n57344\n1114111\n");
    let small = "var code: u8 = 255\nprintln(\"{char(code)} {u8(char(code))}\")";
    assert_eq!(output_of("chars_small", small), "ÿ 255\n");
    assert_panics(
        "chars_too_large",
        "var c = 'é'\nc = 'ā'\nprintln(u8(c))",
        "value does not fit in `u8` at t.imud:4:9",
    );
}

#[test]
fn a_match_works_on_chars() {
    let text = "const PLUS = '+'
const LETTERS: list[char] = \"añ\".chars()
fn string kind(c: char) {
    return match c {
        'a'..='z', '_' => \"letter\"
        '0'..'9' => \"digit\"
        PLUS => \"plus\"
        '\\n' => \"end\"
        else => \"other\"
    }
}
fn main() {
    for c in ['a', 'z', '_', '0', '9', '+', '\\n', 'é'] { print(kind(c) + \" \") }
    println(PLUS)
}
";
    let text = text.replace("const LETTERS: list[char] = \"añ\".chars()\n", "");
    let expected = "letter letter letter digit other plus end other +\n";
    assert_eq!(output_of_program("chars_match", &text), expected);
}

#[test]
fn constants_can_be_made_of_chars() {
    let text = "const fn string spell(from: char, count: int) {
    var text = \"\"
    for i in 0..count { text += string(char(int(from) + i)) }
    return text
}
const LETTERS = spell('a', 5)
const LAST = 'z'
const IS_AFTER = LAST > 'a'
const CODE = int(LAST)
const ALL = ['b', 'a']
fn main() { println(\"{LETTERS} {LAST} {IS_AFTER} {CODE} {ALL}\") }
";
    let expected = "abcde z true 122 ['b', 'a']\n";
    assert_eq!(output_of_program("chars_constants", text), expected);
}

#[test]
fn high_level_files_use_text_and_take_chars_from_others() {
    let dir = workdir("chars_high");
    let library = "levelDefine: medium
import std.string
public fn char first(text: string) { return text.chars()[0] }
public fn bool is_vowel(c: char) { return \"aeiou\".contains(string(c)) }
";
    fs::write(
        dir.join("letters.imud"),
        library.replace(
            "\"aeiou\".contains(string(c))",
            "string.contains(\"aeiou\", string(c))",
        ),
    )
    .unwrap();
    let main = "import letters
for char in 'oi': print(char, '')
c = letters.first('abc')
println(c, str(c) + '!', letters.is_vowel('e'), letters.is_vowel(c))
";
    fs::write(dir.join("t.imud"), main).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "o i a a! true true\n");
}

/// What `check` says first about a program, and its help.
fn problem(test: &str, text: &str) -> String {
    let dir = workdir(test);
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["check", "t.imud"]);
    assert!(!out.status.success(), "accepted: {text}");
    let text = stderr(&out);
    let mut lines = text.lines();
    let title = lines.next().unwrap().trim_start_matches("error: ");
    let help = lines.find_map(|line| line.split_once("help: ").map(|(_, help)| help));
    format!("{title} / {}", help.unwrap_or_default())
}

#[test]
fn wrong_chars_are_explained() {
    let medium = [
        (
            "let c = 'ab'",
            "a `char` is a single character / write text between double quotes, as in `\"ab\"`",
        ),
        (
            "let c = ''",
            "a `char` cannot be empty / write text between double quotes, as in `\"\"`",
        ),
        ("let c = 'a", "unterminated `char` / "),
        ("let c = '\\q'", "unknown escape `\\q` / "),
        (
            "let c: char = \"a\"",
            "expected `char`, found `string` / a `char` goes between single quotes, as in `'a'`",
        ),
        (
            "let c: string = 'a'",
            "expected `string`, found `char` / write text between double quotes, or convert with `string(...)`",
        ),
        (
            "println('a' + 1)",
            "operator `+` cannot be applied to `char` and `int` / calculate with its number, as in `char(int(c) + 1)`",
        ),
        (
            "println(\"abc\"[0] == 'a')",
            "operator `==` cannot be applied to `string` and `char` / text goes between double quotes and a `char` between single ones; `string(...)` converts a `char`",
        ),
        ("println(float('a'))", "cannot convert `char` to `float` / "),
        (
            "println(char(\"a\"))",
            "cannot convert `string` to `char` / a `char` goes between single quotes, and `text.chars()` gives those of a text",
        ),
        ("println(char(1.5))", "cannot convert `float` to `char` / "),
        ("println((1).chars())", "`int` has no `chars` / "),
        (
            "let c = 'a'\nmatch c { 'a' => println(1) }",
            "a `match` on `char` needs an `else` / ",
        ),
        (
            "let c = 'a'\nmatch c { 'a', 'a' => println(1), else => println(2) }",
            "`'a'` is already covered / ",
        ),
        (
            "let c = 'a'\nmatch c { 'z'..='a' => println(1), else => println(2) }",
            "no `char` is in this range / ",
        ),
    ];
    let mut wrong = Vec::new();
    for (index, (body, expected)) in medium.iter().enumerate() {
        let text = format!("levelDefine: medium\nimport std.string\nfn main() {{\n{body}\n}}\n");
        let found = problem(&format!("chars_wrong_{index}"), &text);
        if found != *expected {
            wrong.push((body.to_string(), expected.to_string(), found));
        }
    }
    let others = [
        (
            "fn f(c: char): println(c)\nf('a')\n",
            "there is no `char` at the high level / use `string`, which can have a single character",
        ),
        (
            "println('abc'.chars())\n",
            "`string` has no `chars` / go through the text itself, as in `for c in text`, or use `list(text)`",
        ),
        (
            "levelDefine: low\nfn main() { println('a' as f64) }\n",
            "cannot convert `char` to `f64` / ",
        ),
        (
            "levelDefine: low\nfn main() { println('a' + 1) }\n",
            "operator `+` cannot be applied to `char` and `i32` / calculate with its number, as in `(c as u32 + 1) as char`",
        ),
        (
            "levelDefine: low\nextern \"C\" { fn void f(c: char); }\nfn main() { }\n",
            "`char` cannot go to or come from C / pass its number, as in `c as u32`",
        ),
        (
            "levelDefine: medium\nfn main() { let char = 1 }\n",
            "`char` is a built-in type and cannot be redefined / ",
        ),
    ];
    for (index, (text, expected)) in others.iter().enumerate() {
        let found = problem(&format!("chars_other_{index}"), text);
        if found != *expected {
            wrong.push((text.to_string(), expected.to_string(), found));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
