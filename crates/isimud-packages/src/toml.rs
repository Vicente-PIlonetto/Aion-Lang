//! The part of TOML that `isimud.toml` and `isimud.lock` need. Anything else is an error, so that
//! nobody relies on what does nothing.

use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Bool(bool),
    List(Vec<String>),
    Table(Vec<(String, Value)>),
}

/// A line such as `name = "app"`, which can take several.
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub key: String,
    pub value: Value,
    /// Its first and last line, counted from 1.
    pub lines: (usize, usize),
}

/// What is below a line such as `[package]`.
#[derive(Debug, PartialEq)]
pub struct Table {
    pub name: String,
    /// Whether it is one of several, as in `[[package]]`.
    pub is_one_of_many: bool,
    pub line: usize,
    pub entries: Vec<Entry>,
}

/// Reads the tables of a file. Errors start with the line.
pub fn parse(text: &str) -> Result<Vec<Table>, String> {
    let mut reader = Reader {
        rest: text.trim_start_matches('\u{feff}').chars().peekable(),
        line: 1,
    };
    let tables = reader.tables();
    tables.map_err(|message| format!("line {}: {message}", reader.line))
}

/// A text as it is written in a file.
pub fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

struct Reader<'a> {
    rest: Peekable<Chars<'a>>,
    line: usize,
}

impl Reader<'_> {
    fn tables(&mut self) -> Result<Vec<Table>, String> {
        let mut tables: Vec<Table> = Vec::new();
        loop {
            self.skip_lines()?;
            let Some(&next) = self.rest.peek() else {
                return Ok(tables);
            };
            let line = self.line;
            if next == '[' {
                self.rest.next();
                let is_one_of_many = self.eat('[');
                self.skip_spaces();
                let name = self.word("the name of a table")?;
                self.skip_spaces();
                self.expect(']')?;
                if is_one_of_many {
                    self.expect(']')?;
                }
                let is_again =
                    |table: &Table| table.name == name && !(table.is_one_of_many && is_one_of_many);
                if tables.iter().any(is_again) {
                    return Err(format!("`[{name}]` is already there"));
                }
                self.end_line()?;
                tables.push(Table {
                    name,
                    is_one_of_many,
                    line,
                    entries: Vec::new(),
                });
                continue;
            }
            let key = self.key()?;
            let value = self.value_of(&key)?;
            let end = self.line;
            self.end_line()?;
            let Some(table) = tables.last_mut() else {
                self.line = line;
                return Err("a table such as `[package]` has to come first".to_string());
            };
            if table.entries.iter().any(|entry| entry.key == key) {
                self.line = line;
                return Err(format!("`{key}` is already there"));
            }
            table.entries.push(Entry {
                key,
                value,
                lines: (line, end),
            });
        }
    }

    /// Reads up to where the value starts.
    fn key(&mut self) -> Result<String, String> {
        let key = match self.rest.peek() {
            Some('"' | '\'') => self.text()?,
            _ => self.word("something such as `name = \"app\"`")?,
        };
        self.skip_spaces();
        self.expect('=')?;
        self.skip_spaces();
        Ok(key)
    }

    fn value_of(&mut self, key: &str) -> Result<Value, String> {
        self.value()
            .map_err(|message| format!("`{key}`: {message}"))
    }

    fn value(&mut self) -> Result<Value, String> {
        match self.rest.peek() {
            Some('"' | '\'') => self.text().map(Value::Text),
            Some('[') => self.list(),
            Some('{') => self.table(),
            _ => match self.word("")?.as_str() {
                "true" => Ok(Value::Bool(true)),
                "false" => Ok(Value::Bool(false)),
                _ => Err(VALUES.to_string()),
            },
        }
    }

    fn list(&mut self) -> Result<Value, String> {
        self.rest.next();
        let mut items = Vec::new();
        loop {
            self.skip_lines()?;
            if self.eat(']') {
                return Ok(Value::List(items));
            }
            if !matches!(self.rest.peek(), Some('"' | '\'')) {
                return Err("a list can only have texts in quotes".to_string());
            }
            items.push(self.text()?);
            self.skip_lines()?;
            if !self.eat(',') && self.rest.peek() != Some(&']') {
                return Err("expected `,` or `]` in the list".to_string());
            }
        }
    }

    fn table(&mut self) -> Result<Value, String> {
        self.rest.next();
        let mut fields: Vec<(String, Value)> = Vec::new();
        loop {
            self.skip_spaces();
            if fields.is_empty() && self.eat('}') {
                return Ok(Value::Table(fields));
            }
            let key = self.key()?;
            if self.rest.peek() == Some(&'{') {
                return Err(format!("`{key}`: a table cannot be in another one"));
            }
            let value = self.value_of(&key)?;
            if fields.iter().any(|(known, _)| *known == key) {
                return Err(format!("`{key}` is already there"));
            }
            fields.push((key, value));
            self.skip_spaces();
            if self.eat('}') {
                return Ok(Value::Table(fields));
            }
            self.expect(',')?;
        }
    }

    fn text(&mut self) -> Result<String, String> {
        let mark = self.rest.next();
        let mut text = String::new();
        loop {
            match self.rest.next() {
                found if found == mark => return Ok(text),
                None | Some('\n') => return Err("the text has no end".to_string()),
                Some('\\') if mark == Some('"') => match self.rest.next() {
                    Some(c @ ('\\' | '"')) => text.push(c),
                    _ => return Err("only `\\\\` and `\\\"` can follow a `\\`".to_string()),
                },
                Some(c) if c.is_control() => {
                    return Err("a text cannot have control characters".to_string());
                }
                Some(c) => text.push(c),
            }
        }
    }

    /// Letters, digits, `_` and `-`. None at all is an error, unless `wanted` is empty.
    fn word(&mut self, wanted: &str) -> Result<String, String> {
        let mut word = String::new();
        while let Some(c) = self
            .rest
            .next_if(|c| c.is_ascii_alphanumeric() || "_-".contains(*c))
        {
            word.push(c);
        }
        if word.is_empty() && !wanted.is_empty() {
            return Err(format!("expected {wanted}"));
        }
        Ok(word)
    }

    fn eat(&mut self, wanted: char) -> bool {
        self.rest.next_if_eq(&wanted).is_some()
    }

    fn expect(&mut self, wanted: char) -> Result<(), String> {
        if self.eat(wanted) {
            return Ok(());
        }
        Err(match self.rest.peek() {
            Some(found) if !found.is_control() => format!("expected `{wanted}`, found `{found}`"),
            _ => format!("expected `{wanted}`"),
        })
    }

    fn skip_spaces(&mut self) {
        while self.rest.next_if(|c| matches!(c, ' ' | '\t')).is_some() {}
    }

    /// Goes to the end of the line, where only a comment can be.
    fn end_line(&mut self) -> Result<(), String> {
        self.skip_spaces();
        if self.eat('#') {
            while self.rest.next_if(|c| *c != '\n').is_some() {}
        }
        self.eat('\r');
        match self.rest.peek() {
            None => Ok(()),
            Some('\n') => {
                self.rest.next();
                self.line += 1;
                Ok(())
            }
            Some(found) => Err(format!("expected the end of the line, found `{found}`")),
        }
    }

    /// Skips spaces, comments and line breaks.
    fn skip_lines(&mut self) -> Result<(), String> {
        loop {
            self.skip_spaces();
            if !matches!(self.rest.peek(), Some('#' | '\r' | '\n')) {
                return Ok(());
            }
            self.end_line()?;
        }
    }
}

const VALUES: &str =
    "expected a text in quotes, `true`, `false`, a list in brackets or a table in braces";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_values_are_read() {
        let text = "\u{feff}# x\r\n[package] # y\r\nname = 'a\\b'\nd = \"\\\"\\\\\"\n\n[c]\nlist = [ # z\n  'a', \"b\",\n\n]\n\
                    t = { path = \"p\", on = true }\ne = []\n[[many]]\n[[many]]\na = false";
        let tables = parse(text).unwrap();
        let names: Vec<_> = tables.iter().map(|t| (t.name.as_str(), t.line)).collect();
        assert_eq!(
            names,
            [("package", 2), ("c", 6), ("many", 13), ("many", 14)]
        );
        let entry = |key: &str, value, lines| Entry {
            key: key.to_string(),
            value,
            lines,
        };
        let text = |text: &str| Value::Text(text.to_string());
        assert_eq!(
            tables[0].entries,
            [
                entry("name", text("a\\b"), (3, 3)),
                entry("d", text("\"\\"), (4, 4))
            ]
        );
        let fields = vec![
            ("path".to_string(), text("p")),
            ("on".to_string(), Value::Bool(true)),
        ];
        assert_eq!(
            tables[1].entries,
            [
                entry(
                    "list",
                    Value::List(vec!["a".to_string(), "b".to_string()]),
                    (7, 10)
                ),
                entry("t", Value::Table(fields), (11, 11)),
                entry("e", Value::List(Vec::new()), (12, 12)),
            ]
        );
        assert_eq!(quoted("a\"\\"), r#""a\"\\""#);
    }

    #[test]
    fn mistakes_say_where_they_are() {
        let deep = format!("[a]\nb = {}", "{ c = ".repeat(100_000));
        for (text, message) in [
            (
                "a = 'b'",
                "line 1: a table such as `[package]` has to come first",
            ),
            ("[a]\n[a]", "line 2: `[a]` is already there"),
            ("[a]\n[[a]]", "line 2: `[a]` is already there"),
            ("[a]\nb = 'c'\nb = 'd'", "line 3: `b` is already there"),
            ("[a]\nb", "line 2: expected `=`"),
            ("[a]\nb = c", "line 2: `b`: expected a text in quotes"),
            ("[a]\nb = 1", "line 2: `b`: expected a text in quotes"),
            ("[a]\nb = 'c", "line 2: `b`: the text has no end"),
            ("[a]\nb = \"\\n\"", "line 2: `b`: only `\\\\`"),
            (
                "[a]\nb = 'c' d",
                "line 2: expected the end of the line, found `d`",
            ),
            ("[a]\nb = ['c' 'd']", "line 2: `b`: expected `,` or `]`"),
            ("[a]\nb = [1]", "line 2: `b`: a list can only have texts"),
            ("[a]\nb = ['c',", "line 2: `b`: a list can only have texts"),
            (
                "[a]\nb = { c = 'd', }",
                "line 2: `b`: expected something such as",
            ),
            (
                "[a]\nb = { c = 'd', c = 'd' }",
                "line 2: `b`: `c` is already there",
            ),
            (&deep, "line 2: `b`: `c`: a table cannot be in another one"),
            ("[a", "line 1: expected `]`"),
            ("[]", "line 1: expected the name of a table"),
            ("[a.b]", "line 1: expected `]`, found `.`"),
            ("= 'a'", "line 1: expected something such as"),
        ] {
            let error = parse(text).unwrap_err();
            assert!(error.starts_with(message), "{text:?}: {error}");
        }
    }
}
