//! Messages in Portuguese and Spanish.

use std::fs;
use std::path::Path;

use isimud_diagnostics::Language::{Portuguese, Spanish};
use isimud_diagnostics::{Diagnostic, SourceFile, Span, translate};

#[test]
fn what_is_in_a_message_goes_into_its_translation() {
    let message = "unknown function `soma`";
    assert_eq!(translate(message, Portuguese), "função desconhecida `soma`");
    assert_eq!(translate(message, Spanish), "función desconocida `soma`");
}

#[test]
fn code_is_never_translated() {
    // `a type` is also a text of its own, and here it is a name between backticks.
    let message = "unknown name `a type`";
    assert_eq!(translate(message, Portuguese), "nome desconhecido `a type`");
}

#[test]
fn pieces_of_a_message_are_translated_too() {
    let message = "expected an expression, found end of file";
    assert_eq!(
        translate(message, Portuguese),
        "o esperado era uma expressão, e não o fim do arquivo"
    );
    assert_eq!(
        translate(message, Spanish),
        "se esperaba una expresión, y no el final del archivo"
    );
}

#[test]
fn a_message_without_a_translation_stays() {
    let message = "the moon is full, and nothing handles it";
    assert_eq!(translate(message, Portuguese), message);
}

#[test]
fn a_problem_is_shown_in_a_language() {
    let source = SourceFile::new("a.imud", "soma(1)\n");
    let problem = Diagnostic::error(Span::new(0, 4), "unknown function `soma`")
        .with_help("write the type")
        .in_language(Portuguese);
    assert_eq!(
        problem.render(&source),
        "erro: função desconhecida `soma`
 --> a.imud:1:1
  |
1 | soma(1)
  | ^^^^
  = ajuda: escreva o tipo
"
    );
    assert!(problem.to_json(&source).contains("função desconhecida"));
}

/// Files whose texts are not in messages about programs.
const OTHERS: &[&str] = &[
    "isimud-convert/src/helpers.rs",
    "isimud-driver/src/cache.rs",
    "isimud-driver/src/complete.rs",
    "isimud-driver/src/headers.rs",
    "isimud-driver/src/headers/macros.rs",
    "isimud-driver/src/headers/types.rs",
    "isimud-driver/src/lib.rs",
    "isimud-driver/src/link.rs",
    "isimud-driver/src/symbols.rs",
    "isimud-driver/src/testing.rs",
    "isimud-lexer/src/language.rs",
    "isimud-sema/src/check/complete.rs",
    "isimud-sema/src/check/uses.rs",
];

/// Texts that look like a message, but only help to make one.
const PIECES: &[&str] = &[
    "nothing tells",
    ", of type `{}`",
    "fn {result} {name}({}){end}",
];

/// How the code starts that converting a file writes, which has no other language.
const CODE: &[&str] = &[
    "{",
    "[",
    " {",
    "\n",
    "else if",
    "fn ",
    "for ",
    "let ",
    "levelDefine",
    "not ",
    "var ",
];

/// The strings of Rust code, without those that tell why something cannot happen.
fn strings(code: &str) -> Vec<String> {
    let code = code.split("#[cfg(test)]").next().unwrap();
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(c) = code[at..].chars().next() {
        let rest = &code[at..];
        if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("'\"'") || rest.starts_with("'\\") {
            // A character, which may be a quote.
            at += 2 + rest[2..].find('\'').unwrap() + 1;
            at += usize::from(rest.starts_with("'\\''"));
        } else if c == '"' {
            let mut text = String::new();
            let mut chars = rest[1..].char_indices();
            let end = loop {
                match chars.next().unwrap() {
                    (end, '"') => break end,
                    (_, '\\') => match chars.next().unwrap().1 {
                        'n' => text.push('\n'),
                        '\n' => {
                            let after = chars.as_str();
                            let blank = after.len() - after.trim_start().len();
                            for _ in 0..blank {
                                chars.next();
                            }
                        }
                        escaped => text.push(escaped),
                    },
                    (_, c) => text.push(c),
                }
            };
            let before = code[..at].trim_end();
            let reasons = ["expect(", "unreachable!(", "panic!(", "assert!("];
            if !reasons.iter().any(|reason| before.ends_with(reason)) {
                found.push(text);
            }
            at += 1 + end + 1;
        } else {
            at += c.len_utf8();
        }
    }
    found
}

/// A text with nothing between the braces of what goes in.
fn without_names(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..=start]);
        rest = &rest[start + 1..];
        let end = rest.find(|c: char| c != '_' && !c.is_ascii_alphanumeric());
        if let Some(end) = end.filter(|end| rest[*end..].starts_with('}')) {
            rest = &rest[end..];
        }
    }
    out + rest
}

fn is_prose(text: &str) -> bool {
    let words = text.split(' ').filter(|word| {
        let word = word.trim_matches(|c: char| !c.is_alphabetic());
        word.len() > 1 && word.chars().all(|c| c.is_alphabetic() || c == '-')
    });
    text.contains(' ') && words.count() > 1
}

#[test]
fn each_message_of_the_source_has_translations() {
    let known: Vec<_> = include_str!("../src/messages.txt")
        .lines()
        .map(without_names)
        .collect();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut folders: Vec<_> = ["lexer", "parser", "sema", "mir", "convert", "driver"]
        .map(|name| crates.join(format!("isimud-{name}/src")))
        .into();
    let mut missing = Vec::new();
    let mut count = 0;
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let shown = path.to_str().unwrap().replace('\\', "/");
            if path.is_dir() {
                folders.push(path);
            } else if !OTHERS.iter().any(|other| shown.ends_with(other)) {
                // Git writes other line endings on Windows.
                let code = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
                for text in strings(&code) {
                    let is_code = shown.contains("isimud-convert/")
                        && CODE.iter().any(|start| text.starts_with(start));
                    if !is_prose(&text) || is_code || PIECES.contains(&text.as_str()) {
                        continue;
                    }
                    count += 1;
                    if !known.contains(&without_names(&text)) {
                        missing.push(format!("{shown}: {text}"));
                    }
                }
            }
        }
    }
    assert!(count > 500, "only {count} texts were found");
    let missing = missing.join("\n");
    assert!(missing.is_empty(), "not in messages.txt:\n{missing}");
}
