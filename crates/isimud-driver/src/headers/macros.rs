//! The macros of a header, and the values of those that are numbers or texts.

use std::collections::{HashMap, HashSet};

use super::types::{Type, Types};

/// The file that only includes the header.
pub const MAIN: &str = "isimud_header.c";

/// How deep a value can be in others.
const MAX_DEPTH: usize = 100;

struct Macro {
    takes_values: bool,
    body: String,
}

pub struct Found {
    /// The files whose declarations are wanted.
    pub files: HashSet<String>,
    /// The macros of these files, in order.
    pub own: Vec<String>,
    /// What clang defines before any file.
    pub predefined: HashMap<String, String>,
    all: HashMap<String, Macro>,
}

impl Found {
    pub fn is_empty(&self, name: &str) -> bool {
        self.all
            .get(name)
            .is_some_and(|found| found.body.is_empty())
    }
}

/// Reads what clang writes with `-E -dD`: the macros, after lines that say in which file they are.
///
/// Those of a header of the project come with all that it includes and is not of the system. Of
/// the system, a header comes alone, or with the others of its folder for one like `SDL2/SDL.h`. The parts that a system divides its
/// own headers into come too.
pub fn read(text: &str, header: &str) -> Found {
    let mut found = Found {
        files: HashSet::new(),
        own: Vec::new(),
        predefined: HashMap::new(),
        all: HashMap::new(),
    };
    let mut file = String::new();
    // The file that has the header, and whether that is one of the system.
    let mut main: Option<(String, bool)> = None;
    let mut own = HashSet::new();
    for line in text.lines() {
        if let Some((name, flags)) = place(line) {
            let is_system = flags.contains(&"3");
            let before = std::mem::replace(&mut file, name);
            // Others can come first, with the option `-include`.
            let is_entered = flags.contains(&"1") && before.ends_with(MAIN);
            if main.is_none() && is_entered && !file.starts_with('<') {
                main = Some((file.clone(), is_system));
            }
            let is_wanted = main.as_ref().is_some_and(|(main, main_is_system)| {
                *main == file
                    || !main_is_system && !is_system && !file.ends_with(MAIN)
                    || *main_is_system && is_near(&file, &before, main, header, &found.files)
            });
            if is_wanted && !file.starts_with('<') {
                found.files.insert(file.clone());
            }
            continue;
        }
        if let Some(name) = line.strip_prefix("#undef ") {
            found.all.remove(name.trim());
            continue;
        }
        let Some(rest) = line.strip_prefix("#define ") else {
            continue;
        };
        let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let end = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
        let (name, body) = rest.split_at(end);
        let takes_values = body.starts_with('(');
        let body = body.trim().to_string();
        if main.is_none() {
            found.predefined.insert(name.to_string(), body.clone());
        }
        if found.files.contains(&file) && own.insert(name.to_string()) {
            found.own.push(name.to_string());
        }
        found
            .all
            .insert(name.to_string(), Macro { takes_values, body });
    }
    let Found { own, all, .. } = &mut found;
    own.retain(|name| all.contains_key(name));
    found
}

/// The file and the flags of a line such as `# 12 "stock.h" 1 3`.
fn place(line: &str) -> Option<(String, Vec<&str>)> {
    let (_, rest) = line.strip_prefix("# ")?.split_once(" \"")?;
    let (name, flags) = rest.rsplit_once('"')?;
    let name = name.replace("\\\\", "\\").replace("\\\"", "\"");
    Some((name, flags.split_whitespace().collect()))
}

/// Whether a file of the system, which comes after the file `before`, is a part of this header.
fn is_near(file: &str, before: &str, main: &str, header: &str, known: &HashSet<String>) -> bool {
    let split = |path: &str| {
        let at = path.rfind(['/', '\\']).map_or(0, |at| at + 1);
        (path[..at].to_string(), path[at..].to_string())
    };
    let ((folder, name), (main_folder, main_name)) = (split(file), split(main));
    let stem = main_name.trim_end_matches(".h");
    let is_in = |part: &str| folder.contains(part);
    // On Linux `math.h` has its functions in `bits/mathcalls.h`, and `poll.h` in `sys/poll.h`.
    // On macOS `string.h` has them in `_string.h`, and on Windows `math.h` in `corecrt_math.h`.
    let own = name.trim_start_matches('_');
    let own = own.strip_prefix("corecrt_").unwrap_or(own);
    let is_part = own.starts_with(stem) || is_in("/bits/") || is_in("/asm");
    is_part && known.contains(before)
        || header.contains('/') && !main_folder.is_empty() && folder.starts_with(&main_folder)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A number with its type.
    Whole(i128, &'static str),
    Float(f64, &'static str),
    Text(Vec<u8>),
}

impl Value {
    /// Its type and value, as in a declaration.
    pub fn written(&self) -> String {
        match self {
            Value::Whole(value, kind) => format!("{kind} = {value}"),
            Value::Float(value, kind) => format!("{kind} = {value:?}"),
            Value::Text(_) => String::new(),
        }
    }

    fn whole(&self) -> Option<i128> {
        match self {
            Value::Whole(value, _) => Some(*value),
            _ => None,
        }
    }

    fn float(&self) -> Option<f64> {
        match self {
            Value::Whole(value, _) => Some(*value as f64),
            Value::Float(value, _) => Some(*value),
            Value::Text(_) => None,
        }
    }
}

/// The value in a type of numbers, without the bits that do not fit.
fn fitted(value: i128, kind: &'static str) -> Value {
    let value = match kind {
        "i8" => i128::from(value as i8),
        "u8" => i128::from(value as u8),
        "i16" => i128::from(value as i16),
        "u16" => i128::from(value as u16),
        "i32" => i128::from(value as i32),
        "u32" => i128::from(value as u32),
        "i64" => i128::from(value as i64),
        _ => i128::from(value as u64),
    };
    Value::Whole(value, kind)
}

/// The type of what two numbers make together.
fn common(a: &'static str, b: &'static str) -> &'static str {
    ["u64", "i64", "u32"]
        .into_iter()
        .find(|kind| a == *kind || b == *kind)
        .unwrap_or("i32")
}

#[derive(Debug, Clone, PartialEq)]
enum Word {
    Name(String),
    Value(Value),
    Sign(&'static str),
}

pub struct Reader<'a> {
    found: &'a Found,
    types: &'a Types,
    /// What is being read, as no macro is replaced inside itself.
    within: Vec<String>,
}

impl<'a> Reader<'a> {
    pub fn new(found: &'a Found, types: &'a Types) -> Self {
        Self {
            found,
            types,
            within: Vec::new(),
        }
    }

    /// The value of a macro. Nothing if it is no number or text.
    pub fn value(&mut self, name: &str) -> Option<Value> {
        let found = self
            .found
            .all
            .get(name)
            .filter(|found| !found.takes_values)?;
        let is_known = self.within.iter().any(|known| known == name);
        if is_known || self.within.len() >= MAX_DEPTH {
            return None;
        }
        self.within.push(name.to_string());
        let words = words(&found.body, self.types.long());
        let value = words.and_then(|words| {
            let mut at = 0;
            let value = self.of(&words, &mut at, 0, 0)?;
            (at == words.len()).then_some(value)
        });
        self.within.pop();
        value.filter(|value| !matches!(value, Value::Float(value, _) if !value.is_finite()))
    }

    /// The value of the operators that bind at least this strongly.
    fn of(&mut self, words: &[Word], at: &mut usize, level: u8, depth: usize) -> Option<Value> {
        let mut left = self.first(words, at, depth)?;
        while let Some(Word::Sign(sign)) = words.get(*at) {
            let own = match *sign {
                "|" => 1,
                "^" => 2,
                "&" => 3,
                "<<" | ">>" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => break,
            };
            if own <= level {
                break;
            }
            *at += 1;
            let right = self.of(words, at, own, depth + 1)?;
            left = both(sign, &left, &right)?;
        }
        Some(left)
    }

    fn first(&mut self, words: &[Word], at: &mut usize, depth: usize) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        let word = words.get(*at)?;
        *at += 1;
        match word {
            Word::Value(Value::Text(start)) => {
                let mut text = start.clone();
                loop {
                    let next = match words.get(*at) {
                        Some(Word::Value(value)) => Some(value.clone()),
                        Some(Word::Name(name)) => self.value(name),
                        _ => None,
                    };
                    let Some(Value::Text(more)) = next else { break };
                    text.extend(more);
                    *at += 1;
                }
                Some(Value::Text(text))
            }
            Word::Value(value) => Some(value.clone()),
            Word::Name(name) => self.value(name),
            Word::Sign("(") => {
                if let Some(kind) = self.cast(words, at) {
                    let value = self.first(words, at, depth + 1)?;
                    return match kind {
                        "f32" | "f64" => value.float().map(|value| Value::Float(value, kind)),
                        // Only what is a whole number, as others lose a part.
                        _ => value.whole().map(|value| fitted(value, kind)),
                    };
                }
                let value = self.of(words, at, 0, depth + 1)?;
                let is_closed = words.get(*at) == Some(&Word::Sign(")"));
                *at += 1;
                is_closed.then_some(value)
            }
            Word::Sign(sign @ ("-" | "+" | "~")) => {
                let value = self.first(words, at, depth + 1)?;
                match (value, *sign) {
                    (Value::Float(value, kind), "-") => Some(Value::Float(-value, kind)),
                    (value @ Value::Float(..), "+") => Some(value),
                    (Value::Whole(value, kind), sign) => {
                        let value = match sign {
                            "-" => -value,
                            "~" => !value,
                            _ => value,
                        };
                        Some(fitted(value, common(kind, "i32")))
                    }
                    _ => None,
                }
            }
            Word::Sign(_) => None,
        }
    }

    /// The type in a cast to a number, after its `(`.
    fn cast(&self, words: &[Word], at: &mut usize) -> Option<&'static str> {
        let mut text = String::new();
        for (index, word) in words[*at..].iter().enumerate() {
            match word {
                // A macro with this name comes before a type.
                Word::Name(name) if !self.found.all.contains_key(name) => {
                    text.push_str(name);
                    text.push(' ');
                }
                Word::Sign(")") if index > 0 => {
                    let kind = match self.types.parse_text(&text).ok()? {
                        Type::Number(kind) if kind != "bool" => kind,
                        Type::Char => self.types.character(),
                        _ => return None,
                    };
                    *at += index + 1;
                    return Some(kind);
                }
                _ => return None,
            }
        }
        None
    }
}

fn both(sign: &str, left: &Value, right: &Value) -> Option<Value> {
    let (Value::Whole(a, first), Value::Whole(b, second)) = (left, right) else {
        let (a, b) = (left.float()?, right.float()?);
        let is_wide = |value: &Value| matches!(value, Value::Float(_, "f64"));
        let kind = if is_wide(left) || is_wide(right) {
            "f64"
        } else {
            "f32"
        };
        let value = match sign {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => a / b,
            _ => return None,
        };
        return Some(Value::Float(value, kind));
    };
    let kind = match sign {
        "<<" | ">>" => common(first, "i32"),
        _ => common(first, second),
    };
    // As C changes both to that type first.
    let (a, b) = (fitted(*a, kind).whole()?, fitted(*b, kind).whole()?);
    let value = match sign {
        "|" => a | b,
        "^" => a ^ b,
        "&" => a & b,
        "<<" if (0..64).contains(&b) => a << b,
        ">>" if (0..64).contains(&b) => a >> b,
        "+" => a + b,
        "-" => a - b,
        "*" => a.checked_mul(b)?,
        "/" => a.checked_div(b)?,
        "%" => a.checked_rem(b)?,
        _ => return None,
    };
    Some(fitted(value, kind))
}

fn words(text: &str, long: &'static str) -> Option<Vec<Word>> {
    let mut found = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let length;
        if first.is_ascii_digit() || first == '.' {
            let is_hex = rest.starts_with("0x") || rest.starts_with("0X");
            let mut before = ' ';
            length = rest
                .find(|c| {
                    // The sign in `1e-9`.
                    let is_sign = "+-".contains(c) && !is_hex && "eE".contains(before);
                    before = c;
                    !(is_word(c) || c == '.' || is_sign)
                })
                .unwrap_or(rest.len());
            found.push(Word::Value(number(&rest[..length], long)?));
        } else if is_word(first) {
            length = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
            if rest[length..].starts_with(['"', '\'']) {
                // Such as `L"text"`.
                return None;
            }
            found.push(Word::Name(rest[..length].to_string()));
        } else if first == '"' || first == '\'' {
            let (bytes, end) = quoted(rest, first)?;
            length = end;
            found.push(Word::Value(match (first, bytes.as_slice()) {
                ('"', _) => Value::Text(bytes),
                (_, [byte]) if byte.is_ascii() => Value::Whole((*byte).into(), "i32"),
                _ => return None,
            }));
        } else {
            let signs = [
                "<<", ">>", "||", "&&", "(", ")", "|", "^", "&", "+", "-", "*", "/", "%", "~",
            ];
            let sign = signs.into_iter().find(|sign| rest.starts_with(sign))?;
            length = sign.len();
            found.push(Word::Sign(sign));
        }
        rest = rest[length..].trim_start();
    }
    Some(found)
}

fn number(text: &str, long: &'static str) -> Option<Value> {
    let lower = text.to_ascii_lowercase();
    let is_hex = lower.starts_with("0x");
    if !is_hex && lower.contains(['.', 'e']) {
        let (digits, kind) = match lower.strip_suffix('f') {
            Some(digits) => (digits, "f32"),
            None => (lower.as_str(), "f64"),
        };
        return digits.parse().ok().map(|value| Value::Float(value, kind));
    }
    let digits = lower.trim_end_matches(['u', 'l']);
    let suffix = &lower[digits.len()..];
    let (digits, base) = match digits {
        _ if is_hex => (&digits[2..], 16),
        _ if digits.starts_with("0b") => (&digits[2..], 2),
        _ if digits.len() > 1 && digits.starts_with('0') => (&digits[1..], 8),
        _ => (digits, 10),
    };
    let value = i128::from_str_radix(digits, base).ok()?;
    let is_unsigned = suffix.contains('u');
    let is_wide = suffix.contains("ll") || suffix.contains('l') && long == "i64";
    // The first type that has the number. Only a decimal one is never without sign by itself.
    let kind = [
        ("i32", i128::from(i32::MAX)),
        ("u32", u32::MAX.into()),
        ("i64", i64::MAX.into()),
        ("u64", u64::MAX.into()),
    ]
    .into_iter()
    .find(|(kind, most)| {
        let is_without_sign = kind.starts_with('u');
        value <= *most
            && (!is_wide || kind.ends_with("64"))
            && (!is_unsigned || is_without_sign)
            && (!is_without_sign || is_unsigned || base != 10)
    })?;
    Some(Value::Whole(value, kind.0))
}

/// The bytes between quotation marks, and where the text goes on.
fn quoted(text: &str, mark: char) -> Option<(Vec<u8>, usize)> {
    let mut bytes = Vec::new();
    let mut chars = text.char_indices().skip(1).peekable();
    while let Some((at, c)) = chars.next() {
        if c == mark {
            return Some((bytes, at + c.len_utf8()));
        }
        if c != '\\' {
            bytes.extend(c.encode_utf8(&mut [0; 4]).bytes());
            continue;
        }
        let (_, escape) = chars.next()?;
        let mut digits = |first: &str, base: u32, most: usize| {
            let mut digits = first.to_string();
            while let Some((_, c)) = chars.next_if(|(_, c)| c.is_digit(base) && digits.len() < most)
            {
                digits.push(c);
            }
            u8::from_str_radix(&digits, base).ok()
        };
        bytes.push(match escape {
            'n' => b'\n',
            'r' => b'\r',
            't' => b'\t',
            'a' => 7,
            'b' => 8,
            'v' => 11,
            'f' => 12,
            'e' => 27,
            '\\' | '"' | '\'' | '?' => escape as u8,
            'x' => digits("", 16, usize::MAX)?,
            '0'..='7' => digits(&escape.to_string(), 8, 3)?,
            _ => return None,
        });
    }
    None
}
