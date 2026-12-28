//! What could be written at a place of a file, for editors.
//!
//! The word there is replaced by a name that the checker knows. As the text around it is
//! often unfinished, some ways to finish it are tried until one makes sense.

use std::fs;
use std::path::Path;

use isimud_ast::Level;
use isimud_lexer::{Language, ReservedWords, Token, TokenKind};
use isimud_sema::{Completion, MARKER};

use crate::{Edit, Error, Imports, OpenFiles, load};

/// Lists what could be written in a file at a line and column, both counted from 1, by
/// name. The file may have errors.
pub fn complete(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    line: usize,
    column: usize,
) -> Result<Vec<Completion>, Error> {
    let text = open.read_main(input)?;
    complete_text(input, imports, open, &text, (line, column))
}

/// The same, but after the name of a module of the library that is not imported, it lists what the
/// module has. Then the edit that imports it comes too.
pub fn complete_with_imports(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    (line, column): (usize, usize),
) -> Result<(Vec<Completion>, Option<Edit>), Error> {
    let text = open.read_main(input)?;
    let found = complete_text(input, imports, open, &text, (line, column))?;
    let edit = around_word(&text, line, column)
        .filter(|_| found.is_empty())
        .and_then(|(before, _)| {
            let edit = import_module(&text, module_before(before)?)?;
            (edit.end <= before.len()).then_some(edit)
        });
    let Some(edit) = edit else {
        return Ok((found, None));
    };
    let imported = format!("{}{}{}", &text[..edit.start], edit.text, &text[edit.end..]);
    let line = line + edit.text.matches('\n').count();
    let found = complete_text(input, imports, open, &imported, (line, column))?;
    Ok((found, Some(edit)))
}

/// How to import a module of the library, by the last part of its name. `None` if there is none of that
/// name or if it is there already.
pub fn import_module(text: &str, name: &str) -> Option<Edit> {
    isimud_format::import(text, library_module(name)?)
}

/// The name after `std` of the module of the library with this last part, such as `os.linux`.
pub fn library_module(name: &str) -> Option<&'static str> {
    library().find(|known| known.rsplit('.').next() == Some(name))
}

/// The names after `std` of the modules of the library that programs can import.
fn library() -> impl Iterator<Item = &'static str> {
    load::LIBRARY
        .iter()
        .filter(|(name, _)| *name != isimud_sema::BUILTINS)
        .map(|(name, _)| &name["std.".len()..])
}

/// The name before a dot that ends the text, unless it belongs to something else.
fn module_before(text: &str) -> Option<&str> {
    let text = text.strip_suffix('.')?;
    let is_part = |c: char| c == '_' || c.is_alphanumeric();
    let before = text.trim_end_matches(is_part);
    (!before.ends_with('.')).then(|| &text[before.len()..])
}

fn complete_text(
    input: &Path,
    imports: &Imports,
    open: &OpenFiles,
    text: &str,
    (line, column): (usize, usize),
) -> Result<Vec<Completion>, Error> {
    let Some((before, after)) = around_word(text, line, column) else {
        return Ok(Vec::new());
    };
    let line_before = before.rsplit('\n').next().unwrap_or(before);
    if let Some(level) = line_before.trim_end().strip_suffix(':') {
        if TokenKind::is_level_keyword(level.trim()) {
            let levels = ["high", "low", "medium"];
            return Ok(levels.map(keyword).to_vec());
        }
    }

    let whole = format!("{before}{MARKER}{after}");
    let lexed = isimud_lexer::lex(&whole);
    let is_marker = |token: &Token| matches!(&token.kind, TokenKind::Ident(name) if name == MARKER);
    // In a comment or string there is no such token.
    let Some(at) = lexed.tokens.iter().position(is_marker) else {
        return Ok(Vec::new());
    };
    let in_language = |word| {
        let translated = lexed.language.and_then(|language| language.word(word));
        translated.unwrap_or(word)
    };
    let place = Place::new(&lexed.tokens, at, lexed.level);
    if !place.starts_line && *place.previous(1) == TokenKind::Const {
        return Ok(vec![keyword(in_language("fn"))]);
    }
    if place.names_something_new() {
        return Ok(Vec::new());
    }
    if let Some(path) = place.import_path() {
        let (project, _) = load::load_partly(input, imports, whole, open);
        let found = match path.split_first() {
            None => {
                let mut found = modules(&project.root, &path, input);
                found.extend(project.dependencies.keys().map(|name| module(name)));
                found.sort();
                found.dedup();
                found
            }
            Some((first, inside)) => match project.dependencies.get(*first) {
                None => modules(&project.root, &path, input),
                Some(Ok(package)) => modules_in(&imports.packages[*package].root, inside, input),
                Some(Err(_)) => Vec::new(),
            },
        };
        return Ok(found);
    }

    let rest = after.find('\n').map_or("", |end| &after[end..]);
    let endings: &[&str] = if lexed.level == Level::High {
        &["", ": pass", " = 0"]
    } else {
        &["", " {}", " = 0", " => {}", " f() {}"]
    };
    let closed = place.closers();
    // What follows on the line may belong to what is written or get in its way.
    let finished = endings.iter().flat_map(|ending| {
        [after, rest].map(|after| format!("{before}{MARKER}{closed}{ending}{after}"))
    });
    let mut found = Vec::new();
    for text in std::iter::once(whole.clone()).chain(finished) {
        let (_, loaded) = load::load_partly(input, imports, text, open);
        found = isimud_sema::complete(&loaded.modules);
        if !found.is_empty() {
            break;
        }
    }
    if !matches!(place.previous(1), TokenKind::Arrow | TokenKind::Fn) {
        // Only a function can give nothing.
        found.retain(|item| item.label != "void");
    }
    if *place.previous(1) != TokenKind::In {
        found.retain(|item| item.detail != isimud_sema::FIELDS_DETAIL);
    }
    for word in place.keywords(&found) {
        found.push(keyword(in_language(word)));
    }
    found.sort();
    Ok(found)
}

fn keyword(word: &str) -> Completion {
    Completion::new(word, "keyword", "")
}

/// The text before and after the word at a place. `None` if the place does not exist or is
/// in a number.
fn around_word(text: &str, line: usize, column: usize) -> Option<(&str, &str)> {
    let mut start = 0;
    for _ in 1..line {
        start += text[start..].find('\n')? + 1;
    }
    let rest = &text[start..];
    let rest = rest.split('\n').next().unwrap_or(rest);
    let ends = rest.char_indices().map(|(at, _)| at).chain([rest.len()]);
    let at = start + ends.into_iter().nth(column.checked_sub(1)?)?;
    let is_part = |c: char| c == '_' || c.is_alphanumeric();
    let before = text[..at].trim_end_matches(is_part);
    let after = text[at..].trim_start_matches(is_part);
    let word = &text[before.len()..];
    (at == before.len() || !word.starts_with(char::is_numeric)).then_some((before, after))
}

/// Where a word is among the tokens of a file.
struct Place<'a> {
    before: &'a [Token],
    starts_line: bool,
    level: Level,
    /// The keyword of the innermost block around it. `Eof` outside blocks, and `Colon`
    /// for a block without one.
    block: &'a TokenKind,
}

impl<'a> Place<'a> {
    fn new(tokens: &'a [Token], at: usize, level: Level) -> Self {
        let before = &tokens[..at];
        Self {
            before,
            starts_line: tokens[at].newline_before,
            level,
            block: block_around(before),
        }
    }

    fn previous(&self, back: usize) -> &TokenKind {
        let index = self.before.len().checked_sub(back);
        index.map_or(&TokenKind::Eof, |index| &self.before[index].kind)
    }

    /// Whether the word is a name that the program gives to something.
    fn names_something_new(&self) -> bool {
        if self.starts_line {
            return false;
        }
        match self.previous(1) {
            // Below the high level, the type of a result comes before the name.
            TokenKind::Fn => self.level == Level::High,
            TokenKind::Let
            | TokenKind::Var
            | TokenKind::Struct
            | TokenKind::Enum
            | TokenKind::Interface
            | TokenKind::Class
            | TokenKind::Const
            | TokenKind::For
            | TokenKind::Namespace => true,
            _ => false,
        }
    }

    /// The names before the word if it belongs to the path of an import.
    fn import_path(&self) -> Option<Vec<&str>> {
        if self.starts_line {
            return None;
        }
        let mut path = Vec::new();
        let mut tokens = self.before.iter().rev();
        loop {
            match &tokens.next()?.kind {
                TokenKind::Import => break,
                TokenKind::Dot => match &tokens.next()?.kind {
                    TokenKind::Ident(name) => path.push(name.as_str()),
                    _ => return None,
                },
                _ => return None,
            }
        }
        path.reverse();
        Some(path)
    }

    /// What closes the parentheses and brackets that are open.
    fn closers(&self) -> String {
        let mut open = Vec::new();
        for token in self.before {
            match token.kind {
                TokenKind::LParen => open.push(')'),
                TokenKind::LBracket => open.push(']'),
                TokenKind::LBrace => open.push('}'),
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    open.pop();
                }
                _ => {}
            }
        }
        // Blocks are closed by the text after them, but the braces of an import are not.
        let is_kept = |c: &char| *c != '}' || *self.block == TokenKind::Import;
        open.into_iter().rev().take_while(is_kept).collect()
    }

    /// The keywords that fit, given what else does.
    fn keywords(&self, found: &[Completion]) -> Vec<&'static str> {
        let previous = self.previous(1);
        let is_high = self.level == Level::High;
        if matches!(
            previous,
            TokenKind::Dot | TokenKind::Catch | TokenKind::Except
        ) {
            return Vec::new();
        }
        let starts_statement = self.starts_line
            || match previous {
                TokenKind::LBrace | TokenKind::RBrace | TokenKind::Semicolon => true,
                TokenKind::Indent | TokenKind::Dedent | TokenKind::Eof => true,
                TokenKind::Colon => is_high && !found.is_empty() && !is_type_list(found),
                TokenKind::FatArrow => true,
                _ => false,
            };
        let mut words = Vec::new();
        if starts_statement {
            match self.block {
                TokenKind::Struct => return vec!["const", "fn", "private", "public"],
                TokenKind::Class => {
                    return vec!["abstract", "const", "fn", "private", "protected", "public"];
                }
                TokenKind::Enum => return vec!["const", "fn", "private", "public"],
                TokenKind::Import => return words,
                TokenKind::Match => return vec!["else", "false", "true"],
                _ => {}
            }
            if *self.block == TokenKind::Eof {
                words.extend([
                    "abstract",
                    "class",
                    "const",
                    "enum",
                    "interface",
                    "fn",
                    "import",
                    "namespace",
                    "private",
                    "public",
                    "struct",
                ]);
                if self.level == Level::Low {
                    words.push("extern");
                }
                if !is_high {
                    return words;
                }
            }
            words.extend([
                "break", "case", "continue", "default", "do", "else", "for", "if", "lock", "loop",
                "match", "return", "switch", "try", "while",
            ]);
            words.extend(if is_high {
                &["elif", "except", "pass", "raise"][..]
            } else {
                &["catch", "finally", "let", "throw", "var"][..]
            });
            if self.level == Level::Low {
                words.extend(["defer", "unsafe"]);
            }
        }
        if starts_statement || !found.is_empty() && !is_type_list(found) {
            words.extend(["async", "await", "false", "match", "null", "true"]);
            words.extend(is_high.then_some("not"));
        }
        if starts_statement || !found.is_empty() {
            return words;
        }
        match previous {
            TokenKind::Public | TokenKind::Private => {
                words.extend(["class", "const", "enum", "fn", "interface", "struct"]);
                words.extend((self.level == Level::Low).then_some("extern"));
            }
            TokenKind::Protected => words.extend(["abstract", "const", "fn"]),
            TokenKind::Abstract => words.extend(["class", "fn"]),
            TokenKind::Else => words.extend((!is_high).then_some("if")),
            TokenKind::Ident(_) if *self.previous(2) == TokenKind::For => words.push("in"),
            TokenKind::RParen if !is_high && self.is_after_parameters() => words.push("throws"),
            TokenKind::Ident(_)
            | TokenKind::RParen
            | TokenKind::RBracket
            | TokenKind::Int(_)
            | TokenKind::Float(..)
            | TokenKind::Str(_)
            | TokenKind::Char(_)
            | TokenKind::Bytes(_)
            | TokenKind::StrEnd(_)
            | TokenKind::True
            | TokenKind::False => match self.level {
                Level::High => words.extend(["and", "or"]),
                Level::Medium => {}
                Level::Low => words.push("as"),
            },
            TokenKind::Defer => words.push("unsafe"),
            _ => {}
        }
        words
    }

    fn is_after_parameters(&self) -> bool {
        let mut line = self.before.iter().rev();
        let start = line.find(|token| {
            token.newline_before || matches!(token.kind, TokenKind::Fn | TokenKind::Eof)
        });
        start.is_some_and(|token| {
            matches!(
                token.kind,
                TokenKind::Fn | TokenKind::Public | TokenKind::Private
            )
        })
    }
}

/// Whether only types fit. Where values do, functions such as `len` do too.
fn is_type_list(found: &[Completion]) -> bool {
    !found.iter().any(|item| item.label == "len")
}

/// The keyword of the innermost block that the tokens leave open.
fn block_around(tokens: &[Token]) -> &TokenKind {
    let mut closed = 0usize;
    let open = tokens.iter().rposition(|token| match token.kind {
        TokenKind::RBrace | TokenKind::Dedent => {
            closed += 1;
            false
        }
        TokenKind::LBrace | TokenKind::Indent if closed > 0 => {
            closed -= 1;
            false
        }
        TokenKind::LBrace | TokenKind::Indent => true,
        _ => false,
    });
    let Some(open) = open else {
        return &TokenKind::Eof;
    };
    for token in tokens[..open].iter().rev() {
        match token.kind {
            TokenKind::Struct
            | TokenKind::Enum
            | TokenKind::Interface
            | TokenKind::Class
            | TokenKind::Match
            | TokenKind::Import
            | TokenKind::Fn => return &token.kind,
            TokenKind::FatArrow => break,
            _ if token.newline_before => break,
            _ => {}
        }
    }
    &TokenKind::Colon
}

/// The modules and folders of modules that an import can name after `path`.
fn modules(root: &Path, path: &[&str], input: &Path) -> Vec<Completion> {
    if let ["std", rest @ ..] = path {
        let folder = rest.join(".");
        let start = if rest.is_empty() { "" } else { "." };
        return library()
            .filter_map(|name| name.strip_prefix(&folder)?.strip_prefix(start))
            .filter(|name| !name.contains('.'))
            .map(module)
            .collect();
    }
    let mut found = modules_in(root, path, input);
    if path == ["language"] {
        found.extend(Language::ALL.map(|language| module(language.name())));
        found.sort();
        found.dedup();
    }
    if path.is_empty() {
        found.push(module("language"));
        found.push(module("std"));
        found.sort();
        found.dedup();
    }
    found
}

/// The same for a folder that modules are in, without the library.
fn modules_in(root: &Path, path: &[&str], input: &Path) -> Vec<Completion> {
    let folder = path
        .iter()
        .fold(root.to_path_buf(), |at, name| at.join(name));
    let names = module_names(&folder, Some(input));
    let mut found: Vec<_> = names.iter().map(|name| module(name)).collect();
    found.sort();
    found.dedup();
    found
}

fn module(name: &str) -> Completion {
    Completion::new(name, "module", "")
}

/// The names in a folder that lead to modules.
fn module_names(folder: &Path, except: Option<&Path>) -> Vec<String> {
    // The folder of a file such as `main.imud` is the current one.
    let folder = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    let except = except.and_then(|file| file.canonicalize().ok());
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = entries.filter_map(|entry| {
        let path = entry.path();
        let is_module = if path.is_dir() {
            has_modules(&path)
        } else {
            path.extension().is_some_and(|end| end == "isimud")
                && (except.is_none() || path.canonicalize().ok() != except)
        };
        let name = path.file_stem()?.to_str()?.to_string();
        (is_module && is_name(&name)).then_some(name)
    });
    names.collect()
}

/// How many files and folders to look at before a folder is taken to have modules.
const MAX_ENTRIES: usize = 2000;

/// Whether a folder has modules, at any depth that an import can name.
fn has_modules(folder: &Path) -> bool {
    let mut folders = vec![folder.to_path_buf()];
    let mut seen = 0;
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            seen += 1;
            let path = entry.path();
            // This also ends the search where links lead in circles.
            if seen > MAX_ENTRIES || path.extension().is_some_and(|end| end == "isimud") {
                return true;
            }
            let is_named = path.file_name().and_then(|name| name.to_str());
            if is_named.is_some_and(is_name) && path.is_dir() {
                folders.push(path);
            }
        }
    }
    false
}

/// Whether a text can be a name in a program.
pub fn is_name(text: &str) -> bool {
    let tokens = isimud_lexer::lex(text).tokens;
    matches!(&tokens[0].kind, TokenKind::Ident(name) if name == text)
}
