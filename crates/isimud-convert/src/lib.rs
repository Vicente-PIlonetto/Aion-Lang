//! Changes the level of a file, one level at a time. See ADR 0077.
//!
//! Only what the levels write in different ways changes, so comments, names and line breaks
//! stay. What the file leaves out, such as types and conversions, comes from the type checker.

mod bounds;
mod declarations;
mod helpers;
mod layout;
mod signatures;
mod source;
mod spread;
mod statements;
mod values;
mod walk;

use std::collections::{BTreeSet, HashMap, HashSet};

use isimud_ast::{Program, TypeRef};
use isimud_diagnostics::{Diagnostic, Span};
use isimud_lexer::{Level, ReservedWords, TokenKind, lex};
use isimud_sema::hir::Guest;
use isimud_sema::{Facts, Place};

use bounds::Bounds;
use declarations::Declarations;
use layout::Layout;
use source::Source;
pub use spread::spread;

/// From one level to the next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    HighToMedium,
    MediumToHigh,
    MediumToLow,
    LowToMedium,
}

impl Step {
    /// The steps between two levels.
    pub fn between(from: Level, to: Level) -> &'static [Step] {
        match (from, to) {
            (Level::High, Level::Medium) => &[Step::HighToMedium],
            (Level::High, Level::Low) => &[Step::HighToMedium, Step::MediumToLow],
            (Level::Medium, Level::High) => &[Step::MediumToHigh],
            (Level::Medium, Level::Low) => &[Step::MediumToLow],
            (Level::Low, Level::Medium) => &[Step::LowToMedium],
            (Level::Low, Level::High) => &[Step::LowToMedium, Step::MediumToHigh],
            _ => &[],
        }
    }

    /// The level it leads to.
    pub fn level(self) -> Level {
        match self {
            Step::HighToMedium | Step::LowToMedium => Level::Medium,
            Step::MediumToHigh => Level::High,
            Step::MediumToLow => Level::Low,
        }
    }
}

/// A file that has no errors.
pub struct Input<'a> {
    pub text: &'a str,
    pub program: &'a Program,
    pub facts: &'a Facts,
    /// The file of the library with the functions that the high level has without an import.
    pub builtins: &'a str,
    /// Whether to keep the size of numbers that the low level chooses by itself.
    pub is_exact: bool,
}

struct Edit {
    start: usize,
    end: usize,
    text: String,
}

struct Converter<'a> {
    source: Source<'a>,
    program: &'a Program,
    facts: &'a Facts,
    builtins: &'a str,
    layout: Layout,
    bounds: Bounds<'a>,
    declarations: Declarations,
    edits: Vec<Edit>,
    stops: Vec<Diagnostic>,
    /// The functions to add at the end, by the names they have in this crate.
    helpers: BTreeSet<&'static str>,
    /// The modules of the library that it now needs.
    imports: BTreeSet<&'static str>,
    /// The same for those of Python itself.
    python: BTreeSet<&'static str>,
    /// The functions and types of the file.
    functions: HashSet<&'a str>,
    /// The rests that are compared with 0.
    compared: HashSet<Place>,
    /// Whether something around the value being written gives a number its type.
    is_decided: bool,
    is_exact: bool,
    /// The types of variables declared without a value, until they get their first.
    pending: HashMap<Place, String>,
}

/// The text of a file at the next level, or why it cannot be written there.
pub fn convert(input: &Input, step: Step) -> Result<String, Vec<Diagnostic>> {
    let lexed = lex(input.text);
    let source = Source::new(input.text, step, lexed.tokens);
    let layout = Layout::of(&source, input.program);
    let program = input.program;
    let functions = program.functions.iter().filter(|f| f.owner.is_none());
    let functions = functions.map(|function| function.name.text.as_str());
    let types = program.structs.iter().map(|found| found.name.text.as_str());
    let mut converter = Converter {
        declarations: Declarations::default(),
        bounds: Bounds::of(program, input.facts),
        source,
        program,
        facts: input.facts,
        builtins: input.builtins,
        layout,
        edits: Vec::new(),
        stops: Vec::new(),
        helpers: BTreeSet::new(),
        imports: BTreeSet::new(),
        python: BTreeSet::new(),
        functions: functions.chain(types).collect(),
        compared: HashSet::new(),
        is_decided: false,
        is_exact: input.is_exact,
        pending: HashMap::new(),
    };
    let body = converter.file(lexed.start);
    if !converter.stops.is_empty() {
        let mut stops = converter.stops;
        stops.sort_by_key(|stop| (stop.span.start, stop.span.end));
        stops.dedup_by_key(|stop| (stop.span.start, stop.message.clone()));
        return Err(stops);
    }

    let level = step.level().name();
    let header = &input.text[..lexed.start];
    let mut out = match header.rfind(lexed.level.name()) {
        Some(at) => {
            let after = &header[at + lexed.level.name().len()..];
            format!("{}{level}{after}", other_comments(&header[..at], step))
        }
        None => format!("levelDefine: {level}\n\n"),
    };
    if !out.ends_with('\n') {
        out.push_str("\n\n");
    }
    out.push_str(body.trim_start_matches(['\u{feff}', '\n', '\r']));
    let helpers = converter.written_helpers();
    if !helpers.is_empty() {
        out = format!("{}\n\n{helpers}", out.trim_end());
    }
    for guest in Guest::ALL {
        if body.contains(guest.object()) {
            converter.imports.insert(guest.first());
        }
    }
    for module in converter.python {
        if let Some(edit) = isimud_format::import_path(&out, ["python", module]) {
            out.replace_range(edit.start..edit.end, &edit.text);
        }
    }
    for module in converter.imports {
        if let Some(edit) = isimud_format::import(&out, module) {
            out.replace_range(edit.start..edit.end, &edit.text);
        }
    }
    if let Some(language) = lexed.language {
        out = with_words(&out, language);
    }
    Ok(isimud_format::format(&out).unwrap_or(out))
}

/// The comments above the line with the level.
fn other_comments(text: &str, step: Step) -> String {
    let lines = text.split_inclusive('\n').map(|line| match step {
        Step::HighToMedium if line.starts_with('#') => format!("//{}", &line[1..]),
        Step::MediumToHigh if line.starts_with("//") => format!("#{}", &line[2..]),
        _ => line.to_string(),
    });
    lines.collect()
}

/// Writes the reserved words in the language of the file, as those that were added are not.
fn with_words(text: &str, language: isimud_lexer::Language) -> String {
    let mut out = String::new();
    let mut at = 0;
    let lexed = lex(text);
    let tokens = lexed.tokens.iter().filter(|token| {
        !matches!(
            token.kind,
            TokenKind::Indent | TokenKind::Dedent | TokenKind::Eof | TokenKind::Ident(_)
        )
    });
    // The word that chooses the language comes before it does.
    let mut is_after_import = false;
    for token in tokens {
        if !std::mem::replace(&mut is_after_import, true) {
            continue;
        }
        let word = &text[token.span.start..token.span.end];
        if let Some(own) = language.word(word).filter(|own| *own != word) {
            out.push_str(&text[at..token.span.start]);
            out.push_str(own);
            at = token.span.end;
        }
    }
    out.push_str(&text[at..]);
    out
}

impl Converter<'_> {
    fn stop(&mut self, span: Span, message: &str, help: Option<&str>) {
        let mut stop = Diagnostic::error(span, message);
        if let Some(help) = help {
            stop = stop.with_help(help);
        }
        self.stops.push(stop);
    }

    fn edit(&mut self, start: usize, end: usize, text: impl Into<String>) {
        self.edits.push(Edit {
            start,
            end,
            text: text.into(),
        });
    }

    /// A part of the file with everything in it that changed.
    fn rendered(&self, place: Place) -> String {
        self.with_edits(place, |_| true)
    }

    /// The same without what was added at these places, which belongs to what is next to it.
    fn rendered_without(&self, place: Place, ends: &[usize]) -> String {
        self.with_edits(place, |edit| {
            edit.start != edit.end || !ends.contains(&edit.start)
        })
    }

    fn with_edits(&self, place: Place, is_wanted: impl Fn(&Edit) -> bool) -> String {
        let mut edits: Vec<_> = self
            .edits
            .iter()
            .filter(|edit| edit.start >= place.0 && edit.end <= place.1 && is_wanted(edit))
            .collect();
        // What is only added comes before what takes the place of something.
        edits.sort_by_key(|edit| (edit.start, edit.end != edit.start));
        let mut out = String::new();
        let mut at = place.0;
        for edit in edits {
            if edit.start < at {
                continue;
            }
            out.push_str(&self.source.part(at, edit.start));
            out.push_str(&edit.text);
            at = edit.end;
        }
        out.push_str(&self.source.part(at, place.1));
        out
    }

    /// How the other level writes a type of the file.
    fn type_text(&self, ty: &TypeRef) -> String {
        let text = ty.to_string();
        match self.source.step {
            Step::MediumToLow => source::low_type(&text),
            Step::LowToMedium => self.low_type_text(ty),
            _ => text,
        }
    }

    fn low_type_text(&self, ty: &TypeRef) -> String {
        source::medium_type(&ty.to_string())
    }
}
