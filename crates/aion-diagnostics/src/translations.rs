//! Messages in other languages. They are made in English, and translated once they are shown:
//! `messages.txt` has each text of the source with its translations. See ADR 0071.

use std::sync::OnceLock;

/// A language besides English, for reserved words and messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Portuguese,
    Spanish,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Portuguese, Language::Spanish];

    /// The name after `language.` in an import.
    pub fn name(self) -> &'static str {
        match self {
            Language::Portuguese => "portuguese",
            Language::Spanish => "spanish",
        }
    }

    pub fn from_name(name: &str) -> Option<Language> {
        Self::ALL.into_iter().find(|known| known.name() == name)
    }

    /// The language of a name such as `portuguese`, `pt` or `pt-BR`.
    pub fn from_tag(tag: &str) -> Option<Language> {
        let tag = tag.to_ascii_lowercase();
        match tag.split(['-', '_', '.']).next()? {
            "pt" => Some(Language::Portuguese),
            "es" => Some(Language::Spanish),
            name => Self::from_name(name),
        }
    }
}

/// A part of a text of the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part<'a> {
    Text(&'a str),
    /// Where something goes in, such as `{name}`. Those without a name have a number.
    Hole(&'a str, usize),
}

struct Entry {
    english: Vec<Part<'static>>,
    portuguese: Vec<Part<'static>>,
    spanish: Vec<Part<'static>>,
}

fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let lines = include_str!("messages.txt").lines();
        let lines: Vec<_> = lines
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();
        let entries = lines.chunks_exact(3).map(|lines| Entry {
            english: parts(lines[0]),
            portuguese: parts(&lines[1]["  pt ".len()..]),
            spanish: parts(&lines[2]["  es ".len()..]),
        });
        entries.collect()
    })
}

/// Splits a text as `format!` does. Braces with anything but a name are text.
fn parts(text: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut unnamed = 0;
    let (mut start, mut at) = (0, 0);
    while let Some(found) = text[at..].find(['{', '}']) {
        at += found;
        let rest = &text[at..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            parts.push(Part::Text(&text[start..=at]));
            at += 2;
            start = at;
            continue;
        }
        let name = rest[1..].split('}').next().unwrap_or_default();
        let is_name = name.chars().all(|c| c == '_' || c.is_ascii_alphanumeric());
        if rest.starts_with('}') || !is_name || rest.len() < name.len() + 2 {
            at += 1;
            continue;
        }
        parts.push(Part::Text(&text[start..at]));
        parts.push(Part::Hole(name, unnamed));
        unnamed += usize::from(name.is_empty());
        at += name.len() + 2;
        start = at;
    }
    parts.push(Part::Text(&text[start..]));
    parts.retain(|part| *part != Part::Text(""));
    parts
}

/// A message in another language, or as it is if that is not known.
pub fn translate(message: &str, language: Language) -> String {
    find(message, language).map_or_else(|| message.to_string(), |found| found.text)
}

struct Found {
    text: String,
    /// Whether nothing in it is still in English.
    is_whole: bool,
}

fn find(message: &str, language: Language) -> Option<Found> {
    let mut best: Option<(bool, usize, String)> = None;
    for entry in entries() {
        let mut values = Vec::new();
        if !matches(&entry.english, message, false, &mut values) {
            continue;
        }
        let translation = match language {
            Language::Portuguese => &entry.portuguese,
            Language::Spanish => &entry.spanish,
        };
        let mut is_whole = true;
        let mut text = String::new();
        for part in translation {
            match *part {
                Part::Text(part) => text.push_str(part),
                Part::Hole(name, number) => {
                    let value = values
                        .iter()
                        .find(|value| (value.0, value.1) == (name, number));
                    let Some(&(_, _, value, is_code)) = value else {
                        continue;
                    };
                    if is_code || !has_words(value) {
                        text.push_str(value);
                    } else if let Some(found) = find(value, language) {
                        is_whole &= found.is_whole;
                        text.push_str(&found.text);
                    } else {
                        is_whole = false;
                        text.push_str(value);
                    }
                }
            }
        }
        // Of several, the one that knows the most of the message.
        let known = entry.english.iter().map(|part| match part {
            Part::Text(text) => text.len(),
            Part::Hole(..) => 0,
        });
        let known = known.sum();
        // Texts such as `{} and {last}` say too little to stand around words in English.
        if !is_whole && known < 8 {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|best| (is_whole, known) > (best.0, best.1))
        {
            best = Some((is_whole, known, text));
        }
    }
    best.map(|(is_whole, _, text)| Found { text, is_whole })
}

/// Whether there are words outside of the code in a text.
fn has_words(text: &str) -> bool {
    let mut outside = text.split('`').step_by(2);
    outside.any(|part| part.contains(char::is_alphabetic))
}

/// What went into a hole: its name, its number, the text, and whether it is in code.
type Value<'a> = (&'static str, usize, &'a str, bool);

/// Whether a message was made from a text of the source, and what went into it. What goes
/// into code, between backticks, never ends it.
fn matches<'a>(
    parts: &[Part<'static>],
    message: &'a str,
    is_code: bool,
    values: &mut Vec<Value<'a>>,
) -> bool {
    match parts {
        [] => message.is_empty(),
        [Part::Text(text), rest @ ..] => message.strip_prefix(text).is_some_and(|message| {
            let is_code = is_code ^ (text.matches('`').count() % 2 == 1);
            matches(rest, message, is_code, values)
        }),
        [Part::Hole(name, number), rest @ ..] => {
            let known = values.len();
            let ends = message.char_indices().map(|(at, _)| at);
            let mut is_inside = false;
            for end in ends.chain([message.len()]) {
                if end > 0 && message[..end].ends_with('`') {
                    if is_code {
                        return false;
                    }
                    is_inside = !is_inside;
                }
                if is_inside {
                    continue;
                }
                values.push((name, *number, &message[..end], is_code));
                if matches(rest, &message[end..], is_code, values) {
                    return true;
                }
                values.truncate(known);
            }
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holes<'a>(parts: &[Part<'a>]) -> Vec<Part<'a>> {
        let holes = parts.iter().filter(|part| matches!(part, Part::Hole(..)));
        holes.copied().collect()
    }

    #[test]
    fn each_text_has_its_translations() {
        let lines = include_str!("messages.txt").lines();
        let lines: Vec<_> = lines.skip_while(|line| line.starts_with('#')).collect();
        for lines in lines[1..].chunks(3) {
            let [english, portuguese, spanish] = lines else {
                panic!("{lines:?} is not whole");
            };
            assert!(
                portuguese.starts_with("  pt ") && spanish.starts_with("  es "),
                "{english}"
            );
            let known = holes(&parts(english));
            for translation in [portuguese, spanish] {
                let found = holes(&parts(&translation[5..]));
                assert!(
                    found.iter().all(|hole| known.contains(hole)),
                    "{translation}"
                );
                let ticks = translation.matches('`').count();
                assert_eq!(ticks % 2, 0, "{translation}");
            }
        }
    }

    #[test]
    fn languages_have_tags() {
        for tag in ["portuguese", "pt", "pt-BR", "pt_BR.UTF-8"] {
            assert_eq!(Language::from_tag(tag), Some(Language::Portuguese));
        }
        assert_eq!(Language::from_tag("es-MX"), Some(Language::Spanish));
        assert_eq!(Language::from_tag("english"), None);
    }
}
