//! Writes the first lines of functions and types, which say what they take and give.

use isimud_ast::{Function, Holding, Linkage, Param, Shape, TypeRef};
use isimud_diagnostics::Span;
use isimud_lexer::TokenKind;
use isimud_sema::{Kind, Known, Version};

use crate::layout::{end_of, open_of_type};
use crate::values::piece;
use crate::{Converter, Step};

impl<'a> Converter<'a> {
    pub fn function(&mut self, function: &'a Function) {
        for param in &function.params {
            if let Some(ty) = &param.ty {
                self.check_type(ty);
            }
            if let Some(default) = &param.default {
                self.is_decided = true;
                let (start, end, text) = piece(default, self.free(default));
                self.is_decided = false;
                self.edit(start, end, text);
            }
        }
        if let Some(ty) = &function.result {
            self.check_type(ty);
        }
        if self.source.step == Step::LowToMedium {
            let message = if function.linkage != Linkage::Isimud {
                "functions for other languages are only at the low level"
            } else if function.is_unsafe {
                "`unsafe` is only at the low level"
            } else if function.section.is_some() {
                "sections are only at the low level"
            } else {
                ""
            };
            if !message.is_empty() {
                self.stop(function.name.span, message, None);
                return;
            }
        }
        match self.source.step {
            Step::HighToMedium => self.medium_signature(function),
            Step::MediumToHigh => self.high_signature(function),
            Step::MediumToLow | Step::LowToMedium => {}
        }
        if self.has_body(function) {
            self.block(&function.body, None);
        }
    }

    fn medium_signature(&mut self, function: &'a Function) {
        let name = function.name.span;
        let versions = self.facts.functions.get(&name.start);
        let versions = versions.map_or(&[][..], Vec::as_slice);
        for (position, param) in function.params.iter().enumerate() {
            if param.ty.is_none() && param.name.text != "self" {
                self.param_type(function, param, position, versions);
            }
        }
        let open = self.source.next(name.end, &[TokenKind::LParen]);
        let close = self.source.closing(open);
        let after = close + 1;
        let result = if function.result.is_some() {
            // It goes from after the `->` to the `:`, or to the end of the line without a body.
            let mut end = after + 1;
            while *self.source.kind(end) != TokenKind::Eof
                && *self.source.kind(end) != TokenKind::Colon
                && !self.source.tokens[end].newline_before
            {
                end += 1;
            }
            let last = self.source.end(end - 1);
            let text = self.source.part(self.source.end(after), last);
            self.edit(self.source.end(close), last, "");
            Some(text.trim().to_string()).filter(|text| text != "void")
        } else {
            self.result_type(function, versions)
        };
        if let Some(result) = result {
            self.edit(name.start, name.start, format!("{result} "));
        }
        if versions.iter().any(|version| version.throws) {
            let at = self.source.end(close);
            let at = if function.result.is_some() {
                // After what was taken away.
                self.edits
                    .iter()
                    .rev()
                    .find(|edit| edit.start == at)
                    .map_or(at, |edit| edit.end)
            } else {
                at
            };
            self.edit(at, at, " throws");
        }
    }

    fn result_type(&mut self, function: &Function, versions: &[Version]) -> Option<String> {
        let results: Vec<&Known> = versions.iter().map(|version| &version.result).collect();
        if results.iter().all(|result| result.kind == Kind::Void) {
            return None;
        }
        let first = &results[0].named;
        let is_same = results.iter().all(|result| result.named == *first);
        if let (Some(first), true) = (first, is_same) {
            return Some(first.clone());
        }
        let message = if is_same {
            "the type that this function gives has no name in this file"
        } else {
            "this function gives values of several types"
        };
        self.stop(
            function.name.span,
            message,
            Some("write its result, as in `-> int`"),
        );
        None
    }

    fn param_type(
        &mut self,
        function: &Function,
        param: &Param,
        position: usize,
        versions: &[Version],
    ) {
        let mut types: Vec<&Known> = Vec::new();
        for version in versions {
            if let Some(known) = version.params.get(position) {
                if !types.contains(&known) {
                    types.push(known);
                }
            }
        }
        let name = &param.name.text;
        let help = format!("write it, as in `{name}: int`");
        match types.as_slice() {
            [known] => match &known.text {
                Some(text) => {
                    let at = param.name.span.end;
                    self.edit(at, at, format!(": {text}"));
                }
                None => {
                    let message = format!("the type of `{name}` has no name in this file");
                    self.stop(param.name.span, &message, Some(&help));
                }
            },
            [] => {
                let message = format!(
                    "nothing calls `{}`, so the type of `{name}` is not known",
                    function.name.text
                );
                self.stop(param.name.span, &message, Some(&help));
            }
            _ => {
                let shown = types.iter().filter_map(|known| known.text.as_ref());
                let shown: Vec<_> = shown.map(|text| format!("`{text}`")).collect();
                let message = format!(
                    "`{name}` takes values of several types: {}",
                    shown.join(", ")
                );
                let help = format!(
                    "give the function a type of its own, as in `fn {}[T]({name}: T)`",
                    function.name.text
                );
                self.stop(param.name.span, &message, Some(&help));
            }
        }
    }

    fn high_signature(&mut self, function: &'a Function) {
        let name = function.name.span;
        let mut word = self.source.index(name.start);
        while *self.source.kind(word) != TokenKind::Fn {
            word -= 1;
        }
        let open = self.source.next(name.end, &[TokenKind::LParen]);
        let close = self.source.closing(open);
        if function.result.is_none() {
            return;
        }
        let start = self.source.end(word);
        let text = self.source.part(start, name.start);
        self.edit(start, name.start, " ");
        if text.trim() != "void" {
            let at = self.source.end(close);
            self.edit(at, at, format!(" -> {}", text.trim()));
        }
    }

    /// Changes how a type opens and closes, and the values of its fields.
    pub fn type_body(&mut self, name: Span) {
        let open = open_of_type(&self.source, name.end);
        let end = end_of(&self.source, open);
        match self.source.step {
            Step::HighToMedium => {
                self.edit(self.source.start(open), self.source.end(open), " {");
                let at = self.source.line_end(end);
                self.edit(at, at, "\n}");
            }
            Step::MediumToHigh => {
                let close = self.source.closing(open);
                self.without_commas(open, close);
                self.edit(self.source.start(open), self.source.end(open), ":");
                if close == open + 1 {
                    let blanks = self.source.indentation(self.source.start(open)).to_string();
                    let (start, end) = (self.source.end(open), self.source.end(close));
                    self.edit(start, end, format!("\n{blanks}    pass"));
                } else {
                    self.without_line(close);
                }
            }
            Step::MediumToLow | Step::LowToMedium => {}
        }
    }

    /// Takes away the `}` of a block whose lines are indented.
    pub fn without_line(&mut self, close: usize) {
        let at = self.source.start(close);
        let start = self.source.line_start(at);
        let is_alone = self.source.text[start..at].trim().is_empty() && start > 0;
        self.edit(
            if is_alone { start - 1 } else { at },
            self.source.end(close),
            "",
        );
    }

    /// The commas at the end of lines, which only separate things on the same line.
    pub fn without_commas(&mut self, open: usize, close: usize) {
        let mut index = open + 1;
        while index < close {
            match self.source.kind(index) {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => {
                    index = self.source.closing(index);
                }
                TokenKind::Comma
                    if self.source.tokens[index + 1].newline_before || index + 1 == close =>
                {
                    self.edit(self.source.start(index), self.source.end(index), "");
                }
                _ => {}
            }
            index += 1;
        }
    }

    /// Notes a type that the other level does not have.
    pub fn check_type(&mut self, ty: &TypeRef) {
        let message = match self.source.step {
            Step::LowToMedium if ty.pointers > 0 || ty.holding != Holding::Plain => {
                "pointers are only at the low level"
            }
            Step::LowToMedium if matches!(ty.shape, Shape::Array(_)) => {
                "arrays with a fixed length are only at the low level"
            }
            Step::MediumToLow if ty.shape == Shape::Function => {
                "a function as a value is a pointer at the low level"
            }
            Step::LowToMedium if ty.shape == Shape::Function => {
                "pointers to functions are only at the low level"
            }
            Step::LowToMedium if ty.shape == Shape::View => "views are only at the low level",
            Step::MediumToHigh if ty.name.text == "char" => "the high level has no `char`",
            _ => {
                for inside in ty.args.iter().chain(&ty.params) {
                    self.check_type(inside);
                }
                if let Some(element) = &ty.element {
                    self.check_type(element);
                }
                return;
            }
        };
        self.stop(ty.name.span, message, None);
    }
}
