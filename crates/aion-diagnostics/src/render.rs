use crate::{Language, SourceFile, Span, translate};

/// How bad something is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// It has no meaning, is certainly wrong or breaks a promise of the language. Nothing is built.
    Error,
    /// It may be wrong, or wastes something. The program is built.
    Warning,
}

/// An error or warning tied to a place in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub label: Option<String>,
    pub help: Option<String>,
    /// The language of the texts. English if there is none.
    pub language: Option<Language>,
}

impl Diagnostic {
    pub fn error(span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            span,
            label: None,
            help: None,
            language: None,
        }
    }

    pub fn warning(span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            ..Self::error(span, message)
        }
    }

    /// Text shown next to the underlined code.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A suggestion shown below the code.
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The error with its texts in another language. They have to be in English.
    pub fn in_language(self, language: Language) -> Self {
        let translate = |text: String| translate(&text, language);
        Self {
            severity: self.severity,
            message: translate(self.message),
            span: self.span,
            label: self.label.map(translate),
            help: self.help.map(translate),
            language: Some(language),
        }
    }

    /// What goes before the message and before the suggestion.
    pub fn titles(&self) -> (&'static str, &'static str) {
        let is_warning = self.severity == Severity::Warning;
        match self.language {
            None if is_warning => ("warning", "help"),
            None => ("error", "help"),
            Some(Language::Portuguese) if is_warning => ("aviso", "ajuda"),
            Some(Language::Portuguese) => ("erro", "ajuda"),
            Some(Language::Spanish) if is_warning => ("advertencia", "ayuda"),
            Some(Language::Spanish) => ("error", "ayuda"),
        }
    }

    /// The error as a JSON object, for editors and other tools. Lines and columns
    /// start at 1, and columns count Unicode characters.
    pub fn to_json(&self, source: &SourceFile) -> String {
        let start = source.location(self.span.start);
        let end = source.location(self.span.end);
        // The same in every language.
        let severity = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let help = self.help.as_deref().map_or("null".to_string(), json_string);
        format!(
            "{{\"severity\":\"{severity}\",\"file\":{},\"line\":{},\"column\":{},\"endLine\":{},\"endColumn\":{},\
             \"message\":{},\"help\":{help}}}",
            json_string(source.name()),
            start.line,
            start.column,
            end.line,
            end.column,
            json_string(&self.message),
        )
    }

    pub fn render(&self, source: &SourceFile) -> String {
        let at = source.location(self.span.start);
        let line = source.line_text(at.line);
        let column_byte = (self.span.start - source.line_start(at.line)).min(line.len());
        let (before, rest) = line.split_at(column_byte);

        // A span may run past this line; underline only what is shown.
        let shown = (self.span.end - self.span.start).min(rest.len());
        let carets = "^".repeat(rest[..shown].chars().map(places).sum::<usize>().max(1));
        // Tabs are copied so the carets line up at any tab width.
        let indent: String = before
            .chars()
            .map(|c| match c {
                '\t' => "\t".to_string(),
                _ => " ".repeat(places(c)),
            })
            .collect();
        let label = match &self.label {
            Some(label) => format!(" {label}"),
            None => String::new(),
        };

        // Raw control characters could rewrite what the terminal shows.
        let line: String = line
            .chars()
            .map(|c| match c {
                '\t' => c,
                _ if c.is_control() => char::REPLACEMENT_CHARACTER,
                _ => c,
            })
            .collect();

        let (error, title) = self.titles();
        let gutter = " ".repeat(at.line.to_string().len());
        let mut out = format!(
            "{error}: {}\n{gutter}--> {}:{}:{}\n{gutter} |\n{} | {line}\n{gutter} | {indent}{carets}{label}\n",
            self.message,
            source.name(),
            at.line,
            at.column,
            at.line,
        );
        if let Some(help) = &self.help {
            out.push_str(&format!("{gutter} = {title}: {help}\n"));
        }
        out
    }
}

/// How many places of a terminal a character takes. Follows the wide and combining characters
/// of Unicode by blocks, so a rare one may be off by a place, as in the terminals themselves.
fn places(c: char) -> usize {
    match u32::from(c) {
        // Accents that go over the character before, joiners and choices of how it looks.
        0x300..=0x36F
        | 0x483..=0x489
        | 0x591..=0x5BD
        | 0x610..=0x61A
        | 0x64B..=0x65F
        | 0x1AB0..=0x1AFF
        | 0x1DC0..=0x1DFF
        | 0x200B..=0x200F
        | 0x20D0..=0x20F0
        | 0xFE00..=0xFE0F
        | 0xFE20..=0xFE2F
        | 0xE0100..=0xE01EF => 0,
        // Korean, Chinese and Japanese, full forms, and pictures.
        0x1100..=0x115F
        | 0x231A..=0x231B
        | 0x23E9..=0x23EC
        | 0x2614..=0x2615
        | 0x26A1
        | 0x2705
        | 0x2728
        | 0x274C
        | 0x2753..=0x2755
        | 0x2B50
        | 0x2E80..=0x303E
        | 0x3041..=0xA4CF
        | 0xA960..=0xA97F
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F680..=0x1F6FF
        | 0x1F7E0..=0x1F7EB
        | 0x1F900..=0x1F9FF
        | 0x1FA70..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

/// Writes a text as a JSON string.
pub fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            _ if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
