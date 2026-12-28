//! The functions that a converted file gets, for what only its old level does by itself.

use crate::source::low_type;
use crate::{Converter, Step};

/// What the medium level needs from the high one.
const MEDIUM: &[(&str, &str)] = &[
    (
        "floor_div",
        "// Divides and rounds down, as `//` does at the high level.
fn int floor_div(a: int, b: int) {
    let whole: int = a / b
    if a % b != 0 && (a < 0) != (b < 0) { return whole - 1 }
    return whole
}",
    ),
    (
        "floor_mod",
        "// What is left when dividing rounds down, as `%` gives at the high level.
fn int floor_mod(a: int, b: int) {
    let rest: int = a % b
    if rest != 0 && (rest < 0) != (b < 0) { return rest + b }
    return rest
}",
    ),
    (
        "floor_rest",
        "// What is left when dividing rounds down, as `%` gives at the high level.
fn float floor_rest(a: float, b: float) {
    let rest: float = a % b
    if rest != 0.0 && (rest < 0.0) != (b < 0.0) { return rest + b }
    return rest
}",
    ),
    (
        "position",
        "// A position in a list. One below 0 counts from the end.
fn int position(at: int, length: int) {
    if at < 0 { return at + length }
    return at
}",
    ),
    (
        "limited",
        "// The same, but never outside the list.
fn int limited(at: int, length: int) {
    let from_start: int = at + length if at < 0 else at
    if from_start < 0 { return 0 }
    if from_start > length { return length }
    return from_start
}",
    ),
    (
        "part",
        "// The elements from one position up to another, as many as there are.
fn list[T] part[T](items: list[T], start: int, end: int) {
    let first: int = limited(start, len(items))
    let last: int = limited(end, len(items))
    if first >= last { return [] }
    return items[first..last]
}",
    ),
    (
        "part_from",
        "// The elements from a position on.
fn list[T] part_from[T](items: list[T], start: int) { return items[limited(start, len(items))..] }",
    ),
    (
        "text_part",
        "// The characters from one position up to another, as many as there are.
fn string text_part(text: string, start: int, end: int) {
    let first: int = limited(start, len(text))
    let last: int = limited(end, len(text))
    if first >= last { return \"\" }
    return text[first..last]
}",
    ),
    (
        "text_part_from",
        "// The characters from a position on.
fn string text_part_from(text: string, start: int) { return text[limited(start, len(text))..] }",
    ),
    (
        "repeated",
        "// The elements of a list several times.
fn list[T] repeated[T](items: list[T], times: int) {
    var all: list[T] = []
    for i in 0..times {
        for item in items { all.append(item) }
    }
    return all
}",
    ),
    (
        "at_least_zero",
        "fn int at_least_zero(number: int) { return 0 if number < 0 else number }",
    ),
];

const LOW: &[(&str, &str)] = &[(
    "power",
    "// `base ** exponent` of the medium level.
fn i64 power(base: i64, exponent: i64) {
    var result: i64 = 1
    for i in 0..exponent { result *= base }
    return result
}",
)];

const HIGH: &[(&str, &str)] = &[
    (
        "cut_div",
        "# Divides and leaves out what is after the point, as `/` does at the medium level.
fn cut_div(a: int, b: int) -> int:
    whole = a // b
    if whole < 0 and whole * b != a:
        return whole + 1
    return whole",
    ),
    (
        "cut_mod",
        "# What is left after that, as `%` gives at the medium level.
fn cut_mod(a: int, b: int) -> int:
    rest = a % b
    if rest != 0 and (a < 0) != (b < 0):
        return rest - b
    return rest",
    ),
];

/// The functions that others in these lists call.
fn needed_by(name: &str) -> &'static [&'static str] {
    match name {
        "part" | "part_from" | "text_part" | "text_part_from" => &["limited"],
        "round_to" => &["round"],
        "sorted_by" => &["sorted"],
        _ => &[],
    }
}

impl Converter<'_> {
    /// The name that a function of this file will have in the program.
    pub fn helper(&mut self, name: &'static str) -> String {
        self.helpers.insert(name);
        self.helpers.extend(needed_by(name));
        if matches!(name, "ord" | "chr") {
            self.imports.insert("string");
        }
        self.name_of(name)
    }

    fn name_of(&self, name: &str) -> String {
        // The high level gives these to every file, so its calls have the same name.
        let is_builtin = isimud_sema::BUILTIN_FUNCTIONS.contains(&name);
        let is_variable = self
            .facts
            .variables
            .keys()
            .any(|place| self.text_at(*place) == name);
        if is_builtin && !is_variable && !self.functions.contains(name) {
            name.to_string()
        } else {
            self.fresh(name)
        }
    }

    pub fn written_helpers(&self) -> String {
        let texts = self.helpers.iter().map(|name| {
            let own = match self.source.step {
                Step::HighToMedium => MEDIUM,
                Step::MediumToLow => LOW,
                Step::MediumToHigh => HIGH,
                Step::LowToMedium => &[],
            };
            let own = own.iter().find(|(known, _)| known == name);
            let mut text = match own {
                Some((_, text)) => text.to_string(),
                None => self.library_text(name),
            };
            for local in [
                "rest",
                "whole",
                "first",
                "last",
                "all",
                "item",
                "from_start",
                "result",
            ] {
                if self.functions.contains(local) {
                    text = with_name(&text, local, &self.fresh(&format!("the_{local}")), |_| true);
                }
            }
            for used in [*name].iter().chain(needed_by(name)) {
                let new = self.name_of(used);
                if new != *used {
                    text = with_name(&text, used, &new, |after| after.starts_with(['(', '[']));
                }
            }
            text
        });
        let mut out = texts.collect::<Vec<_>>().join("\n\n");
        if !out.is_empty() {
            out.push('\n');
        }
        if self.source.step == Step::MediumToLow {
            return low_type(&out);
        }
        out
    }

    /// The text of a function that the high level has without an import.
    fn library_text(&self, name: &str) -> String {
        let lines: Vec<_> = self.builtins.lines().collect();
        let is_it = |line: &&str| {
            let head = line.split(['(', '[']).next().unwrap_or_default();
            let after = line.split(&format!(" {name}")).nth(1);
            line.starts_with("public ")
                && !head.is_empty()
                && after.is_some_and(|rest| rest.starts_with(['(', '[']))
        };
        let Some(first) = lines.iter().position(is_it) else {
            return String::new();
        };
        let mut last = first;
        if !lines[first].ends_with('}') {
            while lines[last] != "}" {
                last += 1;
            }
        }
        let mut start = first;
        while start > 0 && lines[start - 1].starts_with("//") {
            start -= 1;
        }
        let text = lines[start..=last].join("\n");
        text.replacen("public ", "", 1)
    }
}

/// Gives something another name, where what comes after it fits.
fn with_name(text: &str, name: &str, new: &str, fits: fn(&str) -> bool) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(name) {
        let after = &rest[at + name.len()..];
        let is_whole = !after.starts_with(|c: char| c == '_' || c.is_alphanumeric());
        let is_name = is_whole
            && fits(after)
            && !rest[..at].ends_with(|c: char| c == '_' || c == '.' || c.is_alphanumeric());
        out.push_str(&rest[..at]);
        out.push_str(if is_name { new } else { name });
        rest = after;
    }
    out + rest
}
