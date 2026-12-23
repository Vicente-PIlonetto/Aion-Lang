//! What the server answers to each kind of request. `None` stands for nothing to say, also
//! where the request makes no sense.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use aion_driver::{
    Completion, Place, Symbol, Symbols, Use, complete, format, mentions, outline, symbols,
    whole_path,
};

use crate::documents::Documents;
use crate::text;
use aion_driver::json::Json;

type Answer = fn(&Documents, &Json) -> Option<Json>;

/// What answers a method.
pub fn find(method: &str) -> Option<Answer> {
    Some(match method {
        "textDocument/completion" => completion,
        "textDocument/hover" => hover,
        "textDocument/definition" => definition,
        "textDocument/references" => references,
        "textDocument/documentSymbol" => document_symbols,
        "textDocument/formatting" => formatting,
        _ => return None,
    })
}

/// The file, its text and the byte that a request is about.
fn asked(documents: &Documents, params: &Json) -> Option<(PathBuf, String, usize)> {
    let path = documents.path(params)?;
    let text = documents.open.read_main(&path).ok()?;
    let offset = text::offset(&text, params.get("position"))?;
    Some((path, text, offset))
}

fn completion(documents: &Documents, params: &Json) -> Option<Json> {
    let (path, text, offset) = asked(documents, params)?;
    let (line, column) = text::line_and_column(&text, offset);
    let imports = documents.imports(&path);
    let found = complete(&path, &imports, &documents.open, line, column).ok()?;
    let is_part = |c: char| c == '_' || c.is_alphanumeric();
    let is_called = text[offset..].trim_start_matches(is_part).starts_with('(');
    let calls = documents.has_snippets && !is_called;
    let items = found.iter().map(|found| completion_item(found, calls));
    Some(Json::List(items.collect()))
}

/// `calls` tells whether to write the parentheses of a call too.
fn completion_item(found: &Completion, calls: bool) -> Json {
    let kind: usize = match found.kind {
        "method" => 2,
        "function" => 3,
        "field" => 5,
        "variable" => 6,
        "class" | "type" => 7,
        "interface" => 8,
        "module" => 9,
        "enum" => 13,
        "keyword" => 14,
        "variant" => 20,
        "constant" => 21,
        "struct" => 22,
        _ => 1,
    };
    // What the program declares comes before the words of the language.
    let order = match found.kind {
        "keyword" => 2,
        "type" => 1,
        _ => 0,
    };
    let label = found.label.as_str();
    let sort = format!("{order}{label}");
    let mut item = vec![
        ("label", label.into()),
        ("kind", kind.into()),
        ("detail", found.detail.as_str().into()),
        ("sortText", sort.as_str().into()),
    ];
    let is_function = matches!(found.kind, "function" | "method");
    if let (Some(takes_values), true) = (found.takes_values, calls && is_function) {
        let end = if takes_values { "($0)" } else { "()$0" };
        item.push(("insertText", format!("{label}{end}").as_str().into()));
        item.push(("insertTextFormat", 2.into()));
    }
    let item = item.into_iter();
    Json::Object(
        item.map(|(name, value)| (name.to_string(), value))
            .collect(),
    )
}

/// The names of a program, and the one at the place that a request is about.
fn name_at(documents: &Documents, params: &Json) -> Option<(PathBuf, Symbols, Use)> {
    let (path, _, offset) = asked(documents, params)?;
    let imports = documents.imports(&path);
    let symbols = symbols(&path, &imports, &documents.open).ok()?;
    let found = symbols.at(offset)?.clone();
    Some((path, symbols, found))
}

fn hover(documents: &Documents, params: &Json) -> Option<Json> {
    let (_, symbols, found) = name_at(documents, params)?;
    if found.details.is_empty() {
        return None;
    }
    let mut shown = format!("```aion\n{}\n```", found.details.join("\n"));
    let comment = symbols.comment(&found);
    if !comment.is_empty() {
        shown += &format!("\n\n{comment}");
    }
    let contents = [
        ("kind", "markdown".into()),
        ("value", shown.as_str().into()),
    ];
    let place = symbols.place(&found);
    Some(Json::object([
        ("contents", Json::object(contents)),
        ("range", text::range(place.text, place.start, place.end)),
    ]))
}

fn definition(documents: &Documents, params: &Json) -> Option<Json> {
    let (_, symbols, found) = name_at(documents, params)?;
    location(documents, &symbols.definition(&found)?)
}

/// `None` for the library, which is inside the compiler.
fn location(documents: &Documents, place: &Place) -> Option<Json> {
    let uri = documents.uri(place.file);
    let location = [
        ("uri", uri.as_str().into()),
        ("range", text::range(place.text, place.start, place.end)),
    ];
    (!place.is_library).then(|| Json::object(location))
}

/// Finds a name in its file, in those that are open and in the project of its file.
fn references(documents: &Documents, params: &Json) -> Option<Json> {
    let (path, all, found) = name_at(documents, params)?;
    let context = params.get("context");
    let with_declaration = *context.get("includeDeclaration") != Json::Bool(false);
    let wanted = all.definition(&found)?;
    let identity = |place: &Place| (key(place), place.start);
    let wanted_place = identity(&wanted);
    // The files that import a module have its name, however they call it.
    let is_module = (wanted.start, wanted.end) == (0, 0);
    let word = if is_module {
        wanted.file.file_stem()?.to_str()?
    } else {
        &wanted.text[wanted.start..wanted.end]
    };

    let mut seen = BTreeSet::new();
    let mut locations = Vec::new();
    for file in mentions(documents.related(&path), word, &documents.open) {
        let imports = documents.imports(&file);
        let Ok(names) = symbols(&file, &imports, &documents.open) else {
            continue;
        };
        for found in names.uses() {
            let place = names.place(found);
            let definition = names.definition(found);
            if definition.is_none_or(|definition| identity(&definition) != wanted_place)
                || !with_declaration && identity(&place) == wanted_place
                || !seen.insert(identity(&place))
            {
                continue;
            }
            locations.extend(location(documents, &place));
        }
    }
    Some(Json::List(locations))
}

/// The one path of a file, whatever way leads to it.
fn key(place: &Place) -> PathBuf {
    if place.is_library {
        // There can be a file of this name.
        return Path::new("<library>").join(place.file);
    }
    whole_path(place.file)
}

fn document_symbols(documents: &Documents, params: &Json) -> Option<Json> {
    let path = documents.path(params)?;
    let text = documents.open.read_main(&path).ok()?;
    let found = outline(&path, &documents.open).ok()?;
    let symbols = found.iter().map(|symbol| document_symbol(&text, symbol));
    Some(Json::List(symbols.collect()))
}

fn document_symbol(text: &str, symbol: &Symbol) -> Json {
    let kind: usize = match symbol.kind {
        "class" => 5,
        "method" => 6,
        "field" => 8,
        "enum" => 10,
        "interface" => 11,
        "function" => 12,
        "constant" => 14,
        "variant" => 22,
        "struct" => 23,
        _ => 13,
    };
    let range = text::range(text, symbol.start, symbol.end);
    let parts = symbol.parts.iter().map(|part| document_symbol(text, part));
    Json::object([
        ("name", symbol.name.as_str().into()),
        ("kind", kind.into()),
        ("range", range.clone()),
        ("selectionRange", range),
        ("children", Json::List(parts.collect())),
    ])
}

/// A file with mistakes stays as it is.
fn formatting(documents: &Documents, params: &Json) -> Option<Json> {
    let path = documents.path(params)?;
    let text = documents.open.read_main(&path).ok()?;
    let formatted = format(&path, &documents.open).ok().flatten();
    let edits = formatted.map(|formatted| {
        Json::object([
            ("range", text::range(&text, 0, text.len())),
            ("newText", formatted.as_str().into()),
        ])
    });
    Some(Json::List(edits.into_iter().collect()))
}
