//! What the names in a file mean and what it declares, for editors.

use std::path::{Path, PathBuf};

use isimud_ast as ast;
use isimud_diagnostics::{SourceFile, Span};
use isimud_sema::Use;

use crate::load::{self, LIBRARY};
use crate::{Error, Imports, OpenFiles};

/// The names of a program that may have errors.
pub struct Symbols {
    sources: Vec<SourceFile>,
    /// Whether each of `sources` is part of the compiler.
    is_library: Vec<bool>,
    uses: Vec<Use>,
}

/// A part of a file, from one byte to another.
#[derive(Debug, Clone, Copy)]
pub struct Place<'a> {
    pub file: &'a Path,
    /// The whole text of the file.
    pub text: &'a str,
    pub start: usize,
    pub end: usize,
    /// Whether the file is part of the compiler, and not on the disk.
    pub is_library: bool,
}

/// A name that a file declares.
#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    pub name: String,
    /// One of `function`, `method`, `struct`, `class`, `enum`, `interface`, `variant`, `field`,
    /// `constant` and `variable`.
    pub kind: &'static str,
    /// Where the name is.
    pub start: usize,
    pub end: usize,
    pub parts: Vec<Symbol>,
}

/// Finds what the names of a program mean.
pub fn symbols(input: &Path, imports: &Imports, open: &OpenFiles) -> Result<Symbols, Error> {
    let text = open.read_main(input)?;
    let (
        _,
        load::Loaded {
            sources, modules, ..
        },
    ) = load::load_partly(input, imports, text, open);
    let is_library = |name: &str| LIBRARY.iter().any(|(known, _)| *known == name);
    let is_library: Vec<_> = modules.iter().map(|m| is_library(&m.name)).collect();
    let mut uses = isimud_sema::uses(&modules);
    // The checker also reads names that the program does not have, such as those of what a
    // shorter form stands for.
    uses.retain(|found| {
        let text = |(module, span): (usize, Span)| sources[module].text().get(span.start..span.end);
        let is_other = found
            .definition
            .is_none_or(|(_, span)| span == Span::new(0, 0));
        let written = text((found.module, found.span));
        let is_name = |text: &str| !text.is_empty() && !text.contains(['(', '"', '\n']);
        written.is_some_and(is_name) && (is_other || written == found.definition.and_then(text))
    });
    Ok(Symbols {
        sources,
        is_library,
        uses,
    })
}

impl Symbols {
    /// The name around a byte of the main file, or that ends right before it.
    pub fn at(&self, offset: usize) -> Option<&Use> {
        let is_around = |found: &&Use| found.span.start <= offset && offset <= found.span.end;
        let mut found = self.uses.iter().filter(|found| found.module == 0);
        found.rfind(is_around)
    }

    pub fn place(&self, found: &Use) -> Place<'_> {
        self.place_at(found.module, found.span)
    }

    /// Where what a name stands for is declared. `None` for what the language itself has.
    pub fn definition(&self, found: &Use) -> Option<Place<'_>> {
        let (module, span) = found.definition?;
        Some(self.place_at(module, span))
    }

    fn place_at(&self, module: usize, span: Span) -> Place<'_> {
        let source = &self.sources[module];
        Place {
            file: Path::new(source.name()),
            text: source.text(),
            start: span.start,
            end: span.end,
            is_library: self.is_library[module],
        }
    }

    pub fn uses(&self) -> impl Iterator<Item = &Use> {
        self.uses.iter()
    }

    /// The comment right above the declaration of what a name stands for, without its marks.
    /// For a module, it is the one at the start of its file, and what the language has comes
    /// with its own.
    pub fn comment(&self, found: &Use) -> String {
        let Some((module, span)) = found.definition else {
            return found.note.to_string();
        };
        let text = self.sources[module].text();
        let content = |line: &str| {
            let line = line.trim();
            let rest = line.strip_prefix("//").or_else(|| line.strip_prefix('#'))?;
            Some(rest.trim().to_string())
        };
        if span == Span::new(0, 0) {
            let lines: Vec<_> = text.lines().map_while(content).collect();
            return lines.join("\n");
        }
        let line = text[..span.start].rfind('\n').unwrap_or(0);
        // That of a function is not about its parameters.
        if text[line..span.start].contains(['(', ',']) {
            return String::new();
        }
        let above = text[..line].lines().rev();
        let mut lines: Vec<_> = above.map_while(content).collect();
        lines.reverse();
        lines.join("\n")
    }
}

/// Lists what a file declares outside functions, in order. It may have errors.
pub fn outline(input: &Path, open: &OpenFiles) -> Result<Vec<Symbol>, Error> {
    let text = open.read_main(input)?;
    let lexed = isimud_lexer::lex(&text);
    let program = isimud_parser::parse_partly(&lexed.tokens, lexed.level);
    let mut found = Vec::new();
    for declared in &program.structs {
        let kind = if declared.is_class { "class" } else { "struct" };
        let fields = declared.fields.iter().map(|field| (&field.name, "field"));
        found.push(symbol(&declared.name, kind, fields));
    }
    for declared in &program.enums {
        let variants = declared.variants.iter();
        let variants = variants.map(|variant| (&variant.name, "variant"));
        found.push(symbol(&declared.name, "enum", variants));
    }
    for declared in &program.interfaces {
        let methods = declared.methods.iter();
        let methods = methods.map(|method| (&method.name, "method"));
        found.push(symbol(&declared.name, "interface", methods));
    }
    for function in program.functions.iter().filter(|f| !f.is_script) {
        let owner = function.owner.as_ref();
        let kind = if owner.is_some() {
            "method"
        } else {
            "function"
        };
        add(&mut found, owner, &function.name, kind);
    }
    for constant in &program.constants {
        let owner = Some(&constant.owner).filter(|owner| !owner.text.is_empty());
        add(&mut found, owner, &constant.name, "constant");
    }
    let scripts = program.functions.iter().filter(|f| f.is_script);
    let statements = scripts.flat_map(|script| &script.body.statements);
    for statement in program.variables.iter().chain(statements) {
        variables(statement, &mut found);
    }
    for symbol in &mut found {
        symbol.parts.sort_by_key(|part| part.start);
    }
    found.sort_by_key(|symbol| symbol.start);
    Ok(found)
}

fn symbol<'a>(
    name: &ast::Name,
    kind: &'static str,
    parts: impl Iterator<Item = (&'a ast::Name, &'static str)>,
) -> Symbol {
    Symbol {
        name: name.text.clone(),
        kind,
        start: name.span.start,
        end: name.span.end,
        parts: parts
            .map(|(name, kind)| symbol(name, kind, std::iter::empty()))
            .collect(),
    }
}

/// Adds something to the type it is in, or outside types.
fn add(found: &mut Vec<Symbol>, owner: Option<&ast::Name>, name: &ast::Name, kind: &'static str) {
    let symbol = symbol(name, kind, std::iter::empty());
    let owner = owner.and_then(|owner| found.iter_mut().find(|known| known.name == owner.text));
    match owner {
        Some(owner) => owner.parts.push(symbol),
        None => found.push(symbol),
    }
}

/// Adds the variables that a statement outside functions gives their first value.
fn variables(statement: &ast::Stmt, found: &mut Vec<Symbol>) {
    let name = match statement {
        ast::Stmt::Let { name, .. } | ast::Stmt::Declare { name, .. } => name,
        ast::Stmt::Assign {
            target, op: None, ..
        } if target.steps.is_empty() => &target.variable,
        ast::Stmt::Together(parts) | ast::Stmt::Unpack { parts, .. } => {
            return parts.iter().for_each(|part| variables(part, found));
        }
        _ => return,
    };
    if !found.iter().any(|known| known.name == name.text) {
        add(found, None, name, "variable");
    }
}

/// The files, among `files`, whose text has a word.
pub fn mentions(files: Vec<PathBuf>, word: &str, open: &OpenFiles) -> Vec<PathBuf> {
    let has = |file: &PathBuf| open.read_main(file).is_ok_and(|text| text.contains(word));
    files.into_iter().filter(has).collect()
}
