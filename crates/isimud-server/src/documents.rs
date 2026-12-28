//! The files that the editor has open, and the errors they have.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use isimud_driver::{CheckOptions, Error, Imports, OpenFiles, check, whole_path};

use crate::{Workspace, notice, text};
use isimud_driver::json::Json;

pub struct Documents {
    workspace: Workspace,
    pub open: OpenFiles,
    /// The open files, by the one path that each has.
    files: BTreeMap<PathBuf, File>,
    /// The open files to check, as they or another one changed.
    unchecked: BTreeSet<PathBuf>,
    /// Whether a file was closed, whose errors may still show.
    has_closed: bool,
    /// What each check of an open file found, by the file that has the errors.
    found: BTreeMap<PathBuf, BTreeMap<PathBuf, Errors>>,
    /// The errors that the editor shows, by URI.
    shown: BTreeMap<String, Json>,
    /// Whether the editor can put the cursor inside what it writes.
    pub has_snippets: bool,
}

struct File {
    /// As the editor writes it.
    uri: String,
    path: PathBuf,
}

/// The errors of one file.
struct Errors {
    uri: String,
    list: Vec<Json>,
}

/// What marks the errors that an import may put right.
pub const UNKNOWN_MODULE: &str = "unknown-module";

impl Documents {
    pub fn new(workspace: Workspace) -> Self {
        Self {
            workspace,
            open: OpenFiles::default(),
            files: BTreeMap::new(),
            unchecked: BTreeSet::new(),
            has_closed: false,
            found: BTreeMap::new(),
            shown: BTreeMap::new(),
            has_snippets: false,
        }
    }

    /// Answers `initialize` with what the server can do.
    pub fn greet(&mut self, params: &Json) -> Json {
        let completion = params.get("capabilities").get("textDocument");
        let item = completion.get("completion").get("completionItem");
        self.has_snippets = *item.get("snippetSupport") == Json::Bool(true);
        let triggers = Json::List(vec![".".into()]);
        let capabilities = [
            // Every change has the whole text.
            ("textDocumentSync", 1.into()),
            (
                "completionProvider",
                Json::object([("triggerCharacters", triggers)]),
            ),
            ("hoverProvider", Json::Bool(true)),
            ("definitionProvider", Json::Bool(true)),
            ("referencesProvider", Json::Bool(true)),
            ("documentSymbolProvider", Json::Bool(true)),
            ("documentFormattingProvider", Json::Bool(true)),
            (
                "documentOnTypeFormattingProvider",
                Json::object([
                    ("firstTriggerCharacter", ":".into()),
                    ("moreTriggerCharacter", Json::List(vec!["\n".into()])),
                ]),
            ),
            (
                "codeActionProvider",
                Json::object([("codeActionKinds", Json::List(vec!["quickfix".into()]))]),
            ),
        ];
        let info = [
            ("name", "isimud".into()),
            ("version", env!("CARGO_PKG_VERSION").into()),
        ];
        Json::object([
            ("capabilities", Json::object(capabilities)),
            ("serverInfo", Json::object(info)),
        ])
    }

    /// Takes in what happened in the editor.
    pub fn notice(&mut self, method: &str, params: &Json) {
        let document = params.get("textDocument");
        let Some(uri) = document.get("uri").text() else {
            return;
        };
        let Some(path) = text::path_of(uri) else {
            return;
        };
        let whole = whole_path(&path);
        match method {
            "textDocument/didOpen" => {
                let Some(text) = document.get("text").text() else {
                    return;
                };
                self.open.add(&path, text.to_string());
                let uri = uri.to_string();
                self.files.insert(whole, File { uri, path });
            }
            "textDocument/didChange" => {
                let changes = params.get("contentChanges").list();
                let text = changes.last().and_then(|change| change.get("text").text());
                let (Some(text), true) = (text, self.files.contains_key(&whole)) else {
                    return;
                };
                self.open.add(&path, text.to_string());
            }
            "textDocument/didClose" => {
                self.open.remove(&path);
                self.files.remove(&whole);
                self.found.remove(&whole);
                self.has_closed = true;
            }
            // The files on the disk that nobody has open may have changed too.
            "textDocument/didSave" => {}
            _ => return,
        }
        // Any other can import this one.
        self.unchecked = self.files.keys().cloned().collect();
    }

    pub fn has_unchecked(&self) -> bool {
        self.has_closed || !self.unchecked.is_empty()
    }

    /// Checks one of the files that wait, if any. Returns the messages that tell the editor what
    /// changed.
    pub fn check_next(&mut self) -> Vec<Json> {
        self.has_closed = false;
        let Some(whole) = self.unchecked.pop_first() else {
            return self.publish();
        };
        let path = self.files[&whole].path.clone();
        let options = CheckOptions {
            open: self.open.clone(),
            imports: self.imports(&path),
            is_module: true,
            target: None,
        };
        let result = check(&path, options);
        let mut errors = BTreeMap::from([(whole.clone(), self.errors_of(&path))]);
        if let Ok(problems) | Err(Error::Program(problems)) = result {
            for problem in &problems {
                let place = problem.place();
                let errors = errors
                    .entry(whole_path(place.file))
                    .or_insert_with(|| self.errors_of(place.file));
                let mut error = vec![
                    ("range", text::range(place.text, place.start, place.end)),
                    ("severity", if problem.is_warning() { 2 } else { 1 }.into()),
                    ("source", "isimud".into()),
                    ("message", problem.message().as_str().into()),
                ];
                if problem.is_unknown_module() {
                    error.push(("code", UNKNOWN_MODULE.into()));
                }
                errors.list.push(text::object(error));
            }
        }
        self.found.insert(whole, errors);
        self.publish()
    }

    fn errors_of(&self, path: &Path) -> Errors {
        Errors {
            uri: self.uri(path),
            list: Vec::new(),
        }
    }

    /// The messages for the files whose errors are not those that the editor shows.
    fn publish(&mut self) -> Vec<Json> {
        let mut now = BTreeMap::new();
        for (checked, errors) in &self.found {
            for (path, errors) in errors {
                // The check of an open file knows best what it has. The errors of others were
                // found through a file that imports them.
                if checked == path || !self.files.contains_key(path) {
                    let list = Json::List(errors.list.clone());
                    now.entry(errors.uri.clone()).or_insert(list);
                }
            }
        }
        for uri in self.shown.keys() {
            now.entry(uri.clone()).or_insert(Json::List(Vec::new()));
        }
        let mut messages = Vec::new();
        for (uri, errors) in &now {
            if self.shown.get(uri) != Some(errors) {
                let params = [
                    ("uri", uri.as_str().into()),
                    ("diagnostics", errors.clone()),
                ];
                let method = "textDocument/publishDiagnostics";
                messages.push(notice(method, Json::object(params)));
            }
        }
        self.shown = now;
        messages
    }

    /// The URI of a file, as the editor writes it if it is open there.
    pub fn uri(&self, path: &Path) -> String {
        let file = self.files.get(&whole_path(path));
        file.map_or_else(|| text::uri_of(path), |file| file.uri.clone())
    }

    /// The path of the file that a request is about.
    pub fn path(&self, params: &Json) -> Option<PathBuf> {
        text::path_of(params.get("textDocument").get("uri").text()?)
    }

    /// What a file can import.
    pub fn imports(&self, path: &Path) -> Imports {
        (self.workspace.imports)(path)
    }

    /// The open files and those of the project that a file belongs to, once each.
    pub fn related(&self, path: &Path) -> Vec<PathBuf> {
        let mut files: BTreeMap<_, _> = self
            .files
            .iter()
            .map(|(whole, file)| (whole.clone(), file.path.clone()))
            .collect();
        for file in (self.workspace.files)(path) {
            if let Ok(file) = std::path::absolute(file) {
                files.entry(whole_path(&file)).or_insert(file);
            }
        }
        files
            .entry(whole_path(path))
            .or_insert_with(|| path.to_path_buf());
        files.into_values().collect()
    }
}
