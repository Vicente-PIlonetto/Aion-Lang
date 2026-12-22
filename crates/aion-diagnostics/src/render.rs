use crate::{SourceFile, Span};

/// A compile error tied to a place in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
    pub label: Option<String>,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(span: Span, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            span,
            label: None,
            help: None,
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

    /// The error as a JSON object, for editors and other tools. Lines and columns
    /// start at 1, and columns count Unicode characters.
    pub fn to_json(&self, source: &SourceFile) -> String {
        let start = source.location(self.span.start);
        let end = source.location(self.span.end);
        let help = self.help.as_deref().map_or("null".to_string(), json_string);
        format!(
            "{{\"file\":{},\"line\":{},\"column\":{},\"endLine\":{},\"endColumn\":{},\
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
        let carets = "^".repeat(rest[..shown].chars().count().max(1));
        // Tabs are copied so the carets line up at any tab width.
        let indent: String = before
            .chars()
            .map(|c| if c == '\t' { '\t' } else { ' ' })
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

        let gutter = " ".repeat(at.line.to_string().len());
        let mut out = format!(
            "error: {}\n{gutter}--> {}:{}:{}\n{gutter} |\n{} | {line}\n{gutter} | {indent}{carets}{label}\n",
            self.message,
            source.name(),
            at.line,
            at.column,
            at.line,
        );
        if let Some(help) = &self.help {
            out.push_str(&format!("{gutter} = help: {help}\n"));
        }
        out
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
