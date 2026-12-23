//! JSON, for the protocol of editors and what other tools print: reading any value and writing it.

use std::fmt;

use crate::json_string;

/// How deep values can be in each other. What editors and tools send stays far below.
const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    /// In the order of the text.
    Object(Vec<(String, Json)>),
}

/// Stands for what is not there, so that looking further needs no checks.
const NOTHING: &Json = &Json::Null;

impl Json {
    pub fn object<const N: usize>(fields: [(&str, Json); N]) -> Self {
        let fields = fields.into_iter();
        Json::Object(
            fields
                .map(|(name, value)| (name.to_string(), value))
                .collect(),
        )
    }

    /// The value of a field. `Null` if there is none.
    pub fn get(&self, name: &str) -> &Json {
        match self {
            Json::Object(fields) => {
                let found = fields.iter().find(|(field, _)| field == name);
                found.map_or(NOTHING, |(_, value)| value)
            }
            _ => NOTHING,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(values) => values,
            _ => &[],
        }
    }

    /// A number that counts something.
    pub fn count(&self) -> Option<usize> {
        match self {
            Json::Number(number) if *number >= 0.0 && number.fract() == 0.0 => {
                Some(*number as usize)
            }
            _ => None,
        }
    }

    /// Reads a whole text. `None` if it is not JSON.
    pub fn parse(text: &str) -> Option<Self> {
        let mut reader = Reader { text, at: 0 };
        let value = reader.value(0)?;
        reader.space();
        (reader.at == text.len()).then_some(value)
    }
}

impl From<&str> for Json {
    fn from(text: &str) -> Self {
        Json::Text(text.to_string())
    }
}

impl From<usize> for Json {
    fn from(number: usize) -> Self {
        Json::Number(number as f64)
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(value) => write!(f, "{value}"),
            Json::Number(number) => write!(f, "{number}"),
            Json::Text(text) => f.write_str(&json_string(text)),
            Json::List(values) => {
                f.write_str("[")?;
                for (index, value) in values.iter().enumerate() {
                    let comma = if index > 0 { "," } else { "" };
                    write!(f, "{comma}{value}")?;
                }
                f.write_str("]")
            }
            Json::Object(fields) => {
                f.write_str("{")?;
                for (index, (name, value)) in fields.iter().enumerate() {
                    let comma = if index > 0 { "," } else { "" };
                    write!(f, "{comma}{}:{value}", json_string(name))?;
                }
                f.write_str("}")
            }
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\r', '\n']).len();
    }

    /// Skips spaces and then `wanted`, if it is next.
    fn takes(&mut self, wanted: &str) -> bool {
        self.space();
        let is_next = self.rest().starts_with(wanted);
        if is_next {
            self.at += wanted.len();
        }
        is_next
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.space();
        match self.rest().chars().next()? {
            '{' => {
                self.at += 1;
                let mut fields = Vec::new();
                if self.takes("}") {
                    return Some(Json::Object(fields));
                }
                loop {
                    self.space();
                    let name = self.string()?;
                    if !self.takes(":") {
                        return None;
                    }
                    fields.push((name, self.value(depth + 1)?));
                    if self.takes("}") {
                        return Some(Json::Object(fields));
                    }
                    if !self.takes(",") {
                        return None;
                    }
                }
            }
            '[' => {
                self.at += 1;
                let mut values = Vec::new();
                if self.takes("]") {
                    return Some(Json::List(values));
                }
                loop {
                    values.push(self.value(depth + 1)?);
                    if self.takes("]") {
                        return Some(Json::List(values));
                    }
                    if !self.takes(",") {
                        return None;
                    }
                }
            }
            '"' => self.string().map(Json::Text),
            '-' | '0'..='9' => {
                let is_part = |c: char| c.is_ascii_digit() || "+-.eE".contains(c);
                let rest = self.rest();
                let end = rest.find(|c| !is_part(c)).unwrap_or(rest.len());
                let number = rest[..end].parse().ok()?;
                self.at += end;
                Some(Json::Number(number))
            }
            _ if self.takes("null") => Some(Json::Null),
            _ if self.takes("true") => Some(Json::Bool(true)),
            _ if self.takes("false") => Some(Json::Bool(false)),
            _ => None,
        }
    }

    fn string(&mut self) -> Option<String> {
        let mut out = String::new();
        self.at += self.rest().strip_prefix('"').map(|_| 1)?;
        loop {
            let c = self.rest().chars().next()?;
            self.at += c.len_utf8();
            match c {
                '"' => return Some(out),
                '\\' => {
                    let c = self.rest().chars().next()?;
                    self.at += c.len_utf8();
                    out.push(match c {
                        '"' | '\\' | '/' => c,
                        'b' => '\u{8}',
                        'f' => '\u{c}',
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        'u' => self.escaped()?,
                        _ => return None,
                    });
                }
                _ if c < ' ' => return None,
                _ => out.push(c),
            }
        }
    }

    /// The character of a `\u`, which can take a second one for its other half.
    fn escaped(&mut self) -> Option<char> {
        let first = self.unit()?;
        if !(0xD800..0xDC00).contains(&first) {
            // The second half alone is no character.
            return Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER));
        }
        let start = self.at;
        if self.rest().starts_with("\\u") {
            self.at += 2;
            let second = self.unit()?;
            if (0xDC00..0xE000).contains(&second) {
                return char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00));
            }
            self.at = start;
        }
        Some(char::REPLACEMENT_CHARACTER)
    }

    fn unit(&mut self) -> Option<u32> {
        let digits = self.rest().get(..4)?;
        let is_hex = digits.chars().all(|c| c.is_ascii_hexdigit());
        let unit = is_hex.then(|| u32::from_str_radix(digits, 16).ok())?;
        self.at += 4;
        unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_read_and_written() {
        for text in [
            "null",
            "[]",
            "{}",
            r#"{"a":[1,-2,0.5,true,false,null],"b":{"c":"\"\\é🦀"}}"#,
        ] {
            assert_eq!(Json::parse(text).unwrap().to_string(), text);
        }
        let spaced = Json::parse(" { \"a\" : [ 1 , 2e2 ] }\r\n").unwrap();
        assert_eq!(spaced.to_string(), r#"{"a":[1,200]}"#);
    }

    #[test]
    fn escapes_are_read() {
        let read = |text: &str| Json::parse(text).unwrap().text().unwrap().to_string();
        assert_eq!(read(r#""\n\t\/\u0041\ud83e\udd80""#), "\n\t/A🦀");
        // Halves alone.
        assert_eq!(
            read(r#""\ud83ex\udd80\ud83e\u0041""#),
            "\u{fffd}x\u{fffd}\u{fffd}A"
        );
    }

    #[test]
    fn what_is_not_json_is_refused() {
        for text in [
            "",
            "{",
            "[1,]",
            "[1",
            "{\"a\"}",
            "{\"a\":1,}",
            "{a:1}",
            "tru",
            "\"",
            "\"\\",
            "\"\\x\"",
            "\"\\u12",
            "\"\\u+123\"",
            "\"\n\"",
            "1 2",
            "--1",
            "é",
        ] {
            assert_eq!(Json::parse(text), None, "{text:?}");
        }
        assert_eq!(Json::parse(&"[".repeat(100_000)), None);
    }

    #[test]
    fn looking_for_what_is_missing_gives_null() {
        let value = Json::parse(r#"{"a":{"b":3}}"#).unwrap();
        assert_eq!(value.get("a").get("b").count(), Some(3));
        assert_eq!(value.get("x").get("y"), &Json::Null);
        assert_eq!(Json::parse("-1").unwrap().count(), None);
        assert_eq!(Json::parse("1.5").unwrap().count(), None);
    }
}
