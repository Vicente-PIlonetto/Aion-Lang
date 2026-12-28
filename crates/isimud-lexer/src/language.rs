//! The reserved words in other languages, which `import language.portuguese` gives a file.
//! See ADR 0070.

use crate::TokenKind;
use isimud_ast::Level;
use isimud_diagnostics::Language;

/// Each reserved word in English, Portuguese and Spanish, without accents. `fn` is an abbreviation
/// that all share.
const WORDS: &[[&str; 3]] = &[
    ["abstract", "abstrata", "abstracta"],
    ["and", "e", "y"],
    ["as", "como", "como"],
    ["async", "assincrona", "asincrona"],
    ["await", "espere", "espera"],
    ["break", "pare", "rompe"],
    ["catch", "capture", "captura"],
    ["class", "classe", "clase"],
    ["const", "constante", "constante"],
    ["continue", "continue", "continua"],
    ["defer", "adie", "aplaza"],
    ["elif", "senao se", "sino si"],
    ["else", "senao", "sino"],
    ["enum", "enumeracao", "enumeracion"],
    ["except", "capture", "captura"],
    ["extern", "externa", "externa"],
    ["false", "falso", "falso"],
    ["finally", "finalmente", "finalmente"],
    ["fn", "fn", "fn"],
    ["for", "para", "para"],
    ["if", "se", "si"],
    ["import", "importe", "importa"],
    ["in", "em", "en"],
    ["interface", "interface", "interfaz"],
    ["let", "seja", "sea"],
    ["loop", "repita", "repite"],
    ["match", "escolha", "segun"],
    ["namespace", "espaco", "espacio"],
    ["not", "nao", "no"],
    ["null", "nulo", "nulo"],
    ["or", "ou", "o"],
    ["pass", "passe", "pasa"],
    ["private", "privado", "privado"],
    ["protected", "protegido", "protegido"],
    ["public", "publico", "publico"],
    ["raise", "lance", "lanza"],
    ["return", "retorne", "devuelve"],
    ["struct", "estrutura", "estructura"],
    ["throw", "lance", "lanza"],
    ["throws", "lanca", "arroja"],
    ["true", "verdadeiro", "verdadero"],
    ["try", "tente", "intenta"],
    ["unsafe", "inseguro", "inseguro"],
    ["var", "variavel", "variable"],
    ["while", "enquanto", "mientras"],
];

/// The words that have accents outside of programs, which can be written with them too.
const ACCENTED: &[&str] = &[
    "assíncrona",
    "asíncrona",
    "continúa",
    "enumeración",
    "enumeração",
    "espaço",
    "lança",
    "não",
    "público",
    "según",
    "senão",
    "senão se",
    "variável",
];

/// The reserved words of a language.
pub trait ReservedWords: Sized {
    /// The word of this language for a reserved word in English.
    fn word(self, english: &str) -> Option<&'static str>;

    /// The usual way to write a word of this language, without accents. `None` if it is
    /// written in another language.
    fn spell(self, word: &str) -> Option<&'static str>;

    /// A message whose code, between backticks, has the words of this language.
    fn in_code(self, message: &str) -> String;
}

impl ReservedWords for Language {
    fn word(self, english: &str) -> Option<&'static str> {
        let row = WORDS.iter().find(|row| row[0] == english)?;
        Some(of(self, row))
    }

    fn spell(self, word: &str) -> Option<&'static str> {
        let word = word.split_whitespace().collect::<Vec<_>>().join(" ");
        let known = WORDS.iter().map(|row| of(self, row));
        known.into_iter().find(|known| {
            let mut parts = word.split(' ').zip(known.split(' '));
            word.split(' ').count() == known.split(' ').count()
                && parts.all(|(word, known)| is_same(word, known))
        })
    }

    fn in_code(self, message: &str) -> String {
        let parts = message.split('`').enumerate();
        let parts = parts.map(|(at, part)| match part {
            // This one tells how a word in English is written.
            "else if" => part.to_string(),
            _ if at % 2 == 1 => translate_code(self, part),
            _ => part.to_string(),
        });
        parts.collect::<Vec<_>>().join("`")
    }
}

/// Code with the words of a language. What is after a dot or in a text is not one.
fn translate_code(language: Language, code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    let mut is_text = false;
    while let Some(first) = rest.chars().next() {
        let is_part = |c: char| c == '_' || c.is_alphanumeric();
        let length = rest.find(|c| !is_part(c)).unwrap_or(rest.len());
        let (word, after) = rest.split_at(length.max(first.len_utf8()));
        is_text ^= first == '"';
        let is_word = !is_text && !out.ends_with('.');
        out.push_str(language.word(word).filter(|_| is_word).unwrap_or(word));
        rest = after;
    }
    out
}

fn of(language: Language, row: &[&'static str; 3]) -> &'static str {
    match language {
        Language::Portuguese => row[1],
        Language::Spanish => row[2],
    }
}

/// What a word of this language means in a file of a level. Only the usual accents can be
/// there: in Spanish `sí` is a name, and `si` is not.
pub(crate) fn read(language: Language, word: &str, level: Level) -> Option<TokenKind> {
    let is_high = level == Level::High;
    let row = WORDS.iter().find(|row| {
        let fits = match row[0] {
            // The other levels have symbols for these, so such short words can be names.
            "and" | "or" | "not" | "except" | "raise" => is_high,
            "catch" | "throw" => !is_high,
            _ => true,
        };
        fits && is_same(word, of(language, row))
    })?;
    Some(TokenKind::from_word(row[0]))
}

fn is_same(word: &str, known: &str) -> bool {
    word == known || ACCENTED.contains(&word) && word.chars().map(plain).eq(known.chars())
}

/// A letter without its accent.
fn plain(c: char) -> char {
    match c {
        'á' | 'ã' => 'a',
        'ç' => 'c',
        'í' => 'i',
        'ó' | 'õ' => 'o',
        'ú' => 'u',
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reserved_word_has_one_meaning() {
        for language in Language::ALL {
            for level in [Level::High, Level::Medium, Level::Low] {
                let mut seen = Vec::new();
                for row in WORDS.iter().filter(|row| row[0] != "elif") {
                    let english = TokenKind::from_word(row[0]);
                    assert!(!matches!(english, TokenKind::Ident(_)), "{}", row[0]);
                    let word = of(language, row);
                    assert!(word.is_ascii(), "{word}");
                    assert_eq!(language.spell(word), Some(word));
                    if let Some(kind) = read(language, word, level) {
                        if kind == english {
                            assert!(!seen.contains(&kind), "{word}");
                            seen.push(kind);
                        }
                    }
                }
                // What a level leaves out: 2 words in high-level files, and 5 in the others.
                let left_out = if level == Level::High { 2 } else { 5 };
                assert_eq!(seen.len(), WORDS.len() - 1 - left_out);
            }
        }
    }

    #[test]
    fn words_can_have_their_usual_accents() {
        let read = |word| read(Language::Portuguese, word, Level::High);
        for word in ACCENTED.iter().filter(|word| !word.contains(' ')) {
            let known = Language::ALL.map(|language| language.spell(word));
            let usual = known.into_iter().flatten().next();
            assert!(usual.is_some_and(str::is_ascii), "{word}");
        }
        assert_eq!(read("senão"), read("senao"));
        assert_eq!(read("sé"), None);
        assert_eq!(Language::Spanish.spell("sí"), None);
    }

    #[test]
    fn the_code_of_messages_has_the_words_of_a_language() {
        let cases = [
            ("`break` outside of a loop", "`pare` outside of a loop"),
            (
                "a break, as in `a if ready else b`",
                "a break, as in `a se ready senao b`",
            ),
            // Not after a dot, in a text, or as a part of a name.
            (
                "`x.for`, `\"for\"` and `for_all`",
                "`x.for`, `\"for\"` and `for_all`",
            ),
            (
                "`else if` is written `elif`",
                "`else if` is written `senao se`",
            ),
        ];
        for (message, wanted) in cases {
            assert_eq!(Language::Portuguese.in_code(message), wanted);
        }
    }
}
