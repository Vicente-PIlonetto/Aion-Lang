//! `isimud lsp`, as an editor talks to it.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdout, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use isimud_driver::json::Json;

use super::*;

struct Editor {
    dir: PathBuf,
    child: Child,
    messages: Receiver<Json>,
    /// What came while something else was waited for.
    notices: Vec<Json>,
    next: usize,
}

fn read_message(input: &mut BufReader<ChildStdout>) -> Option<Json> {
    let mut size = None;
    loop {
        let mut line = String::new();
        input.read_line(&mut line).ok().filter(|read| *read > 0)?;
        if line == "\r\n" {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length: ") {
            size = value.trim().parse().ok();
        }
    }
    let mut content = vec![0; size?];
    input.read_exact(&mut content).ok()?;
    Some(Json::parse(std::str::from_utf8(&content).unwrap()).unwrap())
}

fn quoted(text: &str) -> String {
    Json::from(text).to_string()
}

impl Editor {
    fn new(test: &str) -> Self {
        let mut editor = Self::without_greeting(test);
        let answer = editor.ask("initialize", r#"{"capabilities":{}}"#);
        assert_eq!(answer.get("serverInfo").get("name").text(), Some("isimud"));
        editor.tell("initialized", "{}");
        editor
    }

    fn without_greeting(test: &str) -> Self {
        let dir = workdir(test).canonicalize().unwrap();
        // The answers of Windows have no `\\?\`.
        let dir = PathBuf::from(dir.to_str().unwrap().trim_start_matches(r"\\?\"));
        let mut child = Command::new(env!("CARGO_BIN_EXE_isimud"))
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (sender, messages) = channel();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        std::thread::spawn(move || {
            while let Some(message) = read_message(&mut output) {
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        Self {
            dir,
            child,
            messages,
            notices: Vec::new(),
            next: 0,
        }
    }

    fn send(&mut self, content: &str) {
        let input = self.child.stdin.as_mut().unwrap();
        write!(input, "Content-Length: {}\r\n\r\n{content}", content.len()).unwrap();
        input.flush().unwrap();
    }

    fn receive(&mut self) -> Json {
        self.messages
            .recv_timeout(Duration::from_secs(30))
            .expect("the server says something")
    }

    fn tell(&mut self, method: &str, params: &str) {
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","method":"{method}","params":{params}}}"#
        ));
    }

    fn respond(&mut self, method: &str, params: &str) -> Json {
        self.next += 1;
        let id = self.next;
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#
        ));
        loop {
            let message = self.receive();
            if message.get("id").count() == Some(id) {
                return message;
            }
            self.notices.push(message);
        }
    }

    fn ask(&mut self, method: &str, params: &str) -> Json {
        let answer = self.respond(method, params);
        assert_eq!(answer.get("error"), &Json::Null, "{answer}");
        answer.get("result").clone()
    }

    fn uri(&self, file: &str) -> String {
        let path = self.dir.join(file).to_str().unwrap().replace('\\', "/");
        let slash = if path.starts_with('/') { "" } else { "/" };
        format!("file://{slash}{path}")
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn open(&mut self, file: &str, text: &str) {
        let (uri, text) = (quoted(&self.uri(file)), quoted(text));
        self.tell(
            "textDocument/didOpen",
            &format!(
                r#"{{"textDocument":{{"uri":{uri},"languageId":"isimud","version":1,"text":{text}}}}}"#
            ),
        );
    }

    fn change(&mut self, file: &str, text: &str) {
        let (uri, text) = (quoted(&self.uri(file)), quoted(text));
        self.tell(
            "textDocument/didChange",
            &format!(
                r#"{{"textDocument":{{"uri":{uri},"version":2}},"contentChanges":[{{"text":{text}}}]}}"#
            ),
        );
    }

    fn close(&mut self, file: &str) {
        let uri = quoted(&self.uri(file));
        self.tell(
            "textDocument/didClose",
            &format!(r#"{{"textDocument":{{"uri":{uri}}}}}"#),
        );
    }

    /// Asks about a place, which counts from 0 in UTF-16 units.
    fn at(&mut self, method: &str, file: &str, (line, character): (usize, usize)) -> Json {
        let uri = quoted(&self.uri(file));
        self.ask(
            &format!("textDocument/{method}"),
            &format!(
                r#"{{"textDocument":{{"uri":{uri}}},"position":{{"line":{line},"character":{character}}},"context":{{"includeDeclaration":true}}}}"#
            ),
        )
    }

    /// The code that hovering shows and the text after it.
    fn hover(&mut self, file: &str, place: (usize, usize)) -> String {
        let found = self.at("hover", file, place);
        let text = found.get("contents").get("value").text();
        text.unwrap_or_default().to_string()
    }

    /// Where a definition is: the file, line and character.
    fn definition(&mut self, file: &str, place: (usize, usize)) -> Option<(String, usize, usize)> {
        let found = self.at("definition", file, place);
        (found != Json::Null).then(|| self.place_of(&found))
    }

    fn place_of(&self, location: &Json) -> (String, usize, usize) {
        let start = location.get("range").get("start");
        let uri = location.get("uri").text().unwrap();
        let file = uri.strip_prefix(&self.uri("")).unwrap_or(uri);
        (
            file.to_string(),
            start.get("line").count().unwrap(),
            start.get("character").count().unwrap(),
        )
    }

    /// Waits until a file has exactly these errors.
    fn wait_for_errors(&mut self, file: &str, wanted: &[&str]) -> Json {
        let uri = self.uri(file);
        loop {
            let message = if self.notices.is_empty() {
                self.receive()
            } else {
                self.notices.remove(0)
            };
            let params = message.get("params");
            if message.get("method").text() != Some("textDocument/publishDiagnostics")
                || params.get("uri").text() != Some(&uri)
            {
                continue;
            }
            let found = params.get("diagnostics").list();
            let messages = found
                .iter()
                .map(|error| error.get("message").text().unwrap());
            if messages.eq(wanted.iter().copied()) {
                return params.get("diagnostics").clone();
            }
        }
    }

    fn labels(&mut self, file: &str, place: (usize, usize)) -> Vec<String> {
        let found = self.at("completion", file, place);
        let labels = found.list().iter().map(|item| item.get("label").text());
        labels.map(|label| label.unwrap().to_string()).collect()
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn a_session_starts_and_ends() {
    let mut editor = Editor::without_greeting("lsp_session");
    let early = editor.respond("textDocument/hover", "{}");
    assert_eq!(early.get("error").get("code"), &Json::Number(-32002.0));

    let answer = editor.ask("initialize", r#"{"capabilities":{}}"#);
    let can = answer.get("capabilities");
    for name in [
        "hoverProvider",
        "definitionProvider",
        "referencesProvider",
        "documentSymbolProvider",
        "documentFormattingProvider",
    ] {
        assert_eq!(can.get(name), &Json::Bool(true), "{name}");
    }
    let unknown = editor.respond("textDocument/rename", "{}");
    assert_eq!(unknown.get("error").get("code"), &Json::Number(-32601.0));
    // What is not known and wants no answer is skipped.
    editor.tell("$/setTrace", r#"{"value":"off"}"#);

    assert_eq!(editor.ask("shutdown", "null"), Json::Null);
    let late = editor.respond("textDocument/hover", "{}");
    assert_eq!(late.get("error").get("code"), &Json::Number(-32600.0));
    editor.tell("exit", "null");
    assert!(editor.child.wait().unwrap().success());
}

#[test]
fn leaving_without_a_goodbye_is_a_failure() {
    let mut editor = Editor::new("lsp_exit");
    editor.tell("exit", "null");
    assert_eq!(editor.child.wait().unwrap().code(), Some(1));

    // The editor is gone.
    let mut editor = Editor::new("lsp_gone");
    drop(editor.child.stdin.take());
    assert_eq!(editor.child.wait().unwrap().code(), Some(1));
}

#[test]
fn what_is_no_message_does_not_end_the_server() {
    let mut editor = Editor::new("lsp_broken");
    editor.send("{");
    let answer = editor.receive();
    assert_eq!(answer.get("error").get("code"), &Json::Number(-32700.0));
    let answer = editor.respond("textDocument/hover", "[]");
    assert_eq!(answer.get("result"), &Json::Null);
    let answer = editor.respond(
        "textDocument/hover",
        r#"{"textDocument":{"uri":"untitled:a"},"position":{"line":0,"character":0}}"#,
    );
    assert_eq!(answer.get("result"), &Json::Null);
    assert_eq!(editor.ask("shutdown", "null"), Json::Null);
}

#[test]
fn errors_follow_the_text() {
    let mut editor = Editor::new("lsp_errors");
    editor.open("a.imud", "x = \"🦀\" + missing\n");
    let found = editor.wait_for_errors("a.imud", &["unknown name `missing`"]);
    let range = found.list()[0].get("range");
    // The crab takes two units.
    assert_eq!(
        range.to_string(),
        r#"{"start":{"line":0,"character":11},"end":{"line":0,"character":18}}"#
    );
    assert_eq!(found.list()[0].get("severity"), &Json::Number(1.0));

    editor.change("a.imud", "x = \"🦀\"\n");
    editor.wait_for_errors("a.imud", &[]);
    editor.change("a.imud", "x = [1, 2\n");
    let found = editor.at("hover", "a.imud", (0, 0));
    assert_eq!(found, Json::Null);
}

/// The text of a file after an edit of the server.
fn edited(text: &str, edit: &Json) -> String {
    let offset = |name: &str| {
        let place = edit.get("range").get(name);
        let line = place.get("line").count().unwrap();
        let before: usize = text.split_inclusive('\n').take(line).map(str::len).sum();
        before + place.get("character").count().unwrap()
    };
    let new = edit.get("newText").text().unwrap();
    format!(
        "{}{new}{}",
        &text[..offset("start")],
        &text[offset("end")..]
    )
}

#[test]
fn a_module_of_the_library_is_imported_when_it_is_missing() {
    let mut editor = Editor::new("lsp_add_import");
    let text = "import language.portuguese\nx = io.input()\ny = io.input()\nz = none.a()\n";
    editor.open("a.imud", text);
    let unknown = ["io", "io", "none"].map(|name| format!("módulo desconhecido `{name}`"));
    let errors = editor.wait_for_errors("a.imud", &unknown.each_ref().map(String::as_str));
    let uri = editor.uri("a.imud");
    let found = editor.ask(
        "textDocument/codeAction",
        &format!(
            r#"{{"textDocument":{{"uri":"{uri}"}},"range":{},"context":{{"diagnostics":{errors}}}}}"#,
            errors.list()[0].get("range")
        ),
    );
    let [action] = found.list() else {
        panic!("{found}");
    };
    assert_eq!(
        action.get("title").text(),
        Some("Adicionar o import de `std.io`")
    );
    let edits = action.get("edit").get("changes").get(&uri);
    assert_eq!(
        edited(text, &edits.list()[0]),
        text.replacen('\n', "\nimporte std.io\n", 1)
    );

    // Choosing a suggestion does the same.
    let text = "x = 1\nprintln(io.)\n";
    editor.change("a.imud", text);
    let found = editor.at("completion", "a.imud", (1, 11));
    let is_input = |item: &&Json| item.get("label").text() == Some("input");
    let item = found.list().iter().find(is_input).expect("`io` has it");
    let edit = &item.get("additionalTextEdits").list()[0];
    assert_eq!(edited(text, edit), format!("import std.io\n\n{text}"));

    // A namespace stays first.
    let text = "namespace a\nprintln(io.)\n";
    editor.change("a.imud", text);
    let found = editor.at("completion", "a.imud", (1, 11));
    let item = found.list().iter().find(is_input).expect("`io` has it");
    let edit = &item.get("additionalTextEdits").list()[0];
    let expected = "namespace a\n\nimport std.io\nprintln(io.)\n";
    assert_eq!(edited(text, edit), expected);

    // Not for a variable, nor for a module that is there.
    editor.change("a.imud", "io = 1\nprintln(io.)\n");
    assert!(
        !editor
            .labels("a.imud", (1, 11))
            .contains(&"input".to_string())
    );
    editor.change("a.imud", "import std.io\nprintln(io.)\n");
    let found = editor.at("completion", "a.imud", (1, 11));
    assert!(!found.list().is_empty());
    assert_eq!(found.list()[0].get("additionalTextEdits"), &Json::Null);
}

#[test]
fn lines_are_indented_while_typing() {
    let mut editor = Editor::new("lsp_indent");
    let text = "if true:\n    pass\n    else:\n";
    editor.open("a.imud", text);
    let found = editor.at("onTypeFormatting", "a.imud", (2, 9));
    assert_eq!(
        edited(text, &found.list()[0]),
        "if true:\n    pass\nelse:\n"
    );
    let found = editor.at("onTypeFormatting", "a.imud", (1, 8));
    assert_eq!(found, Json::List(Vec::new()));
}

#[test]
fn warnings_are_not_errors() {
    let mut editor = Editor::new("lsp_warnings");
    let text = "levelDefine: low\nimport std.memory\nfn main() {\n\
                let p: *i32 = memory.alloc::<i32>(1)\nprintln(p == null)\n}\n";
    editor.open("a.imud", text);
    let message = "nothing frees the memory of `p`\n\
                   help: write `defer unsafe { memory.free(p) }` after it";
    let found = editor.wait_for_errors("a.imud", &[message]);
    assert_eq!(found.list()[0].get("severity"), &Json::Number(2.0));
}

#[test]
fn errors_of_other_files_show_there() {
    let mut editor = Editor::new("lsp_imports");
    editor.write("lib.imud", "public fn one(): return missing\n");
    editor.open("main.imud", "import lib\nprintln(lib.one())\n");
    editor.wait_for_errors("lib.imud", &["unknown name `missing`"]);

    // Text that is not saved counts for the files that import it.
    editor.open("lib.imud", "public fn uno(): return 1\n");
    editor.wait_for_errors("main.imud", &["module `lib` has no `one`"]);
    editor.change("lib.imud", "public fn one(): return 1\n");
    editor.wait_for_errors("main.imud", &[]);

    // Once closed, the disk counts again.
    editor.close("lib.imud");
    editor.wait_for_errors("lib.imud", &["unknown name `missing`"]);

    // Without open files, nothing is left to show.
    editor.close("main.imud");
    editor.wait_for_errors("lib.imud", &[]);
}

#[test]
fn hovering_shows_types() {
    let mut editor = Editor::new("lsp_hover");
    let text = "\
# Adds them.
# Slowly.
fn sum(a: int, b: int) -> int:
    total = a + b
    return total

class Point:
    x: int
    fn moved(self, by: int) -> int:
        return self.x + by

point = Point(x: 1)
names = [\"a\"]
println(sum(point.x, point.moved(2)))
println(names)
";
    editor.open("a.imud", text);
    let code = |text: &str| format!("```isimud\n{text}\n```");
    let sum = code("fn sum(a: int, b: int) -> int") + "\n\nAdds them.\nSlowly.";
    assert_eq!(editor.hover("a.imud", (13, 9)), sum);
    // Where it is declared, and at the end of the word.
    assert_eq!(editor.hover("a.imud", (2, 6)), sum);
    for (place, wanted) in [
        ((3, 12), "a: int"),
        ((4, 12), "total: int"),
        ((9, 21), "Point.x: int"),
        ((11, 0), "point: Point"),
        ((11, 9), "class Point"),
        ((11, 14), "Point.x: int"),
        ((13, 19), "Point.x: int"),
        ((13, 28), "fn Point.moved(by: int) -> int"),
        ((14, 8), "names: list[string]"),
    ] {
        assert_eq!(editor.hover("a.imud", place), code(wanted), "{place:?}");
    }
    // Neither a comment nor a number says anything.
    assert_eq!(editor.hover("a.imud", (0, 4)), "");
    assert_eq!(editor.hover("a.imud", (11, 17)), "");
}

#[test]
fn hovering_works_below_the_high_level() {
    let mut editor = Editor::new("lsp_hover_low");
    editor.open(
        "a.imud",
        "levelDefine: medium

const LIMIT = 10
enum Shape { Circle(radius: float), Empty }

// How big it is.
fn float area(shape: Shape) {
    match shape {
        Circle(r) => { return r * r }
        Empty => { return 0.0 }
    }
}

fn main() {
    let shape = Shape.Circle(2.0)
    for i in 0..LIMIT { println(i) }
    println(area(shape))
}
",
    );
    editor.wait_for_errors("a.imud", &[]);
    let code = |text: &str| format!("```isimud\n{text}\n```");
    for (place, wanted) in [
        ((7, 11), "shape: Shape"),
        ((8, 10), "Shape.Circle(radius: float)"),
        ((8, 30), "r: float"),
        ((9, 9), "Shape.Empty"),
        ((14, 17), "enum Shape"),
        ((14, 23), "Shape.Circle(radius: float)"),
        ((15, 17), "const LIMIT: int = 10"),
        ((15, 32), "i: int"),
    ] {
        assert_eq!(editor.hover("a.imud", place), code(wanted), "{place:?}");
    }
    let area = code("fn float area(shape: Shape)") + "\n\nHow big it is.";
    assert_eq!(editor.hover("a.imud", (16, 13)), area);
}

#[test]
fn hovering_explains_what_the_language_has() {
    let mut editor = Editor::new("lsp_hover_known");
    editor.open(
        "a.imud",
        "names = [\"a\"]
names.append(\"b\")
println(names.pop(), len(names), max(1, 2), \"a\".upper())
ages = {\"ana\": 1}
println(ages.get(\"ana\", 0))
jobs = Channel[int]()
jobs.send(1)
count = 1
fn next_count():
    global count
    count += 1
next_count()
enum Shape:
    Circle(radius: float)
",
    );
    let code = |text: &str| format!("```isimud\n{text}\n```");
    let ends = "\n\nWrites a value and ends the line";
    for (place, wanted) in [
        ((1, 7), code("fn append(value: string)")),
        ((2, 2), code("println") + ends),
        ((2, 15), code("fn pop() -> string")),
        ((4, 14), code("fn get(key: string, otherwise: int) -> int")),
        (
            (5, 8),
            code("Channel") + "\n\nTakes values from one thread to another",
        ),
        ((6, 6), code("fn send(value: int)")),
        ((9, 12), code("count: int")),
        ((10, 5), code("count: int")),
        ((13, 12), code("Shape.Circle.radius: float")),
    ] {
        assert_eq!(editor.hover("a.imud", place), wanted, "{place:?}");
    }
    assert!(editor.hover("a.imud", (2, 34)).contains("The largest"));
    assert!(editor.hover("a.imud", (2, 49)).contains("fn upper"));
    assert_eq!(editor.definition("a.imud", (1, 7)), None);
    let wanted = Some(("a.imud".to_string(), 7, 0));
    assert_eq!(editor.definition("a.imud", (10, 5)), wanted);
}

#[test]
fn a_function_for_any_type_shows_those_it_had() {
    let mut editor = Editor::new("lsp_versions");
    editor.open(
        "a.imud",
        "fn twice(value):\n    return value + value\n\nprintln(twice(1))\nprintln(twice(\"a\"))\n",
    );
    assert_eq!(
        editor.hover("a.imud", (1, 12)),
        "```isimud\nvalue: int\nvalue: string\n```"
    );
}

#[test]
fn definitions_are_found_in_any_file() {
    let mut editor = Editor::new("lsp_definition");
    editor.write(
        "shapes/round.imud",
        "public const PI = 3\n\npublic class Circle:\n    r: int\n",
    );
    editor.open(
        "main.imud",
        "import shapes.round
import std.math
from_here = 1
if from_here > 0:
    from_here = 2
c = round.Circle(r: from_here)
c.r = round.PI
println(math.abs(-1))
",
    );
    let round = "shapes/round.imud".to_string();
    let main = "main.imud".to_string();
    for (place, wanted) in [
        ((0, 10), Some((round.clone(), 0, 0))),
        ((3, 5), Some((main.clone(), 2, 0))),
        // The first value makes the variable.
        ((4, 6), Some((main.clone(), 2, 0))),
        ((5, 5), Some((round.clone(), 0, 0))),
        ((5, 12), Some((round.clone(), 2, 13))),
        ((5, 17), Some((round.clone(), 3, 4))),
        ((5, 22), Some((main.clone(), 2, 0))),
        ((6, 0), Some((main.clone(), 5, 0))),
        ((6, 2), Some((round.clone(), 3, 4))),
        ((6, 12), Some((round.clone(), 0, 13))),
        // The library is inside the compiler, not in a file.
        ((7, 14), None),
        ((7, 18), None),
    ] {
        assert_eq!(editor.definition("main.imud", place), wanted, "{place:?}");
    }
    assert!(editor.hover("main.imud", (7, 14)).contains("fn abs"));
}

#[test]
fn definitions_are_found_in_packages() {
    let mut editor = Editor::new("lsp_packages");
    editor.write(
        "shapes/isimud.toml",
        "[package]\nname = \"shapes\"\nlib = \"src/lib.imud\"\n",
    );
    let lib =
        "import circle\n# Three times.\npublic fn area(r: int): return circle.squared(r) * 3\n";
    editor.write("shapes/src/lib.imud", lib);
    editor.write(
        "shapes/src/circle.imud",
        "public fn squared(r: int): return r * r\n",
    );
    editor.write(
        "app/isimud.toml",
        "[package]\nname = \"app\"\n[dependencies]\ngeo = { path = \"../shapes\" }\n",
    );
    editor.open(
        "app/src/main.imud",
        "import geo\nprintln(geo.area(2), missing)\n",
    );
    editor.wait_for_errors("app/src/main.imud", &["unknown name `missing`"]);
    assert!(
        editor
            .hover("app/src/main.imud", (1, 13))
            .contains("Three times.")
    );
    let found = editor.definition("app/src/main.imud", (1, 13)).unwrap();
    assert_eq!(found, ("shapes/src/lib.imud".to_string(), 2, 10));

    // A file of the package has the imports of the package.
    editor.open("shapes/src/lib.imud", &lib.replace("squared", "cubed"));
    editor.wait_for_errors("shapes/src/lib.imud", &["module `circle` has no `cubed`"]);
}

#[test]
fn references_are_found_in_the_whole_project() {
    let mut editor = Editor::new("lsp_references");
    editor.write("isimud.toml", "[package]\nname = \"app\"\n");
    editor.write("src/main.imud", "import prices\nprintln(prices.total(1))\n");
    editor.write(
        "tests/all.imud",
        "import prices.{total}\nfn test_total(): assert(total(1) == 2)\n",
    );
    let text = "public fn total(n: int) -> int: return n + 1\n";
    editor.write("src/prices.imud", text);
    editor.open("src/prices.imud", text);
    let found = editor.at("references", "src/prices.imud", (0, 11));
    let mut places: Vec<_> = found.list().iter().map(|at| editor.place_of(at)).collect();
    places.sort();
    let place = |file: &str, line, character| (file.to_string(), line, character);
    assert_eq!(
        places,
        [
            place("src/main.imud", 1, 15),
            place("src/prices.imud", 0, 10),
            place("tests/all.imud", 0, 15),
            place("tests/all.imud", 1, 24),
        ]
    );
    // Those of a variable stay in its function.
    let found = editor.at("references", "src/prices.imud", (0, 39));
    assert_eq!(found.list().len(), 2);
}

#[test]
fn suggestions_know_the_open_text() {
    let mut editor = Editor::new("lsp_completion");
    editor.write("lib.imud", "public fn one(): return 1\n");
    editor.open("main.imud", "import lib\nx = \"🦀\" + lib.");
    assert_eq!(editor.labels("main.imud", (1, 15)), ["one"]);
    editor.open("lib.imud", "public fn uno(n: int): return n\n");
    let found = editor.at("completion", "main.imud", (1, 15));
    let item = &found.list()[0];
    assert_eq!(item.get("label").text(), Some("uno"));
    assert_eq!(item.get("detail").text(), Some("fn uno(n: int) -> int"));
    assert_eq!(item.get("kind"), &Json::Number(3.0));
}

#[test]
fn functions_without_a_name_know_what_is_around_them() {
    let mut editor = Editor::new("lsp_closures");
    editor.open("main.imud", "step = 10\nadd = fn(x: int): x + st");
    let labels = editor.labels("main.imud", (1, 24));
    assert!(labels.contains(&"step".to_string()), "{labels:?}");
    editor.open(
        "main.imud",
        "step = 10\nadd = fn(x: int): x + step\nprintln(add(1))\n",
    );
    // Where it is, and in the function.
    for place in [(0, 1), (1, 23)] {
        let found = editor.at("references", "main.imud", place);
        assert_eq!(found.list().len(), 2, "{place:?}: {found}");
    }
    let found = editor.at("references", "main.imud", (1, 18));
    assert_eq!(found.list().len(), 2, "{found}");
}

#[test]
fn a_file_is_formatted_and_outlined() {
    let mut editor = Editor::new("lsp_document");
    let text =
        "class  Point:\n  x:int\n  fn moved(self): return 1\nfn main_part():\n  pass\nlimit = 1\n";
    editor.open("a.imud", text);
    let params = format!(
        r#"{{"textDocument":{{"uri":{}}},"options":{{"tabSize":4,"insertSpaces":true}}}}"#,
        quoted(&editor.uri("a.imud"))
    );
    let edits = editor.ask("textDocument/formatting", &params);
    let [edit] = edits.list() else {
        panic!("{edits}");
    };
    let formatted = edit.get("newText").text().unwrap();
    assert!(
        formatted.starts_with("class Point:\n    x: int\n"),
        "{formatted}"
    );
    assert_eq!(
        edit.get("range").to_string(),
        r#"{"start":{"line":0,"character":0},"end":{"line":6,"character":0}}"#
    );

    let found = editor.ask("textDocument/documentSymbol", &params);
    let name = |symbol: &Json| symbol.get("name").text().unwrap().to_string();
    let names: Vec<_> = found.list().iter().map(name).collect();
    assert_eq!(names, ["Point", "main_part", "limit"]);
    let parts: Vec<_> = found.list()[0]
        .get("children")
        .list()
        .iter()
        .map(name)
        .collect();
    assert_eq!(parts, ["x", "moved"]);

    // One with mistakes stays as it is.
    editor.change("a.imud", "x = (\n");
    assert_eq!(
        editor.ask("textDocument/formatting", &params).list().len(),
        0
    );
}

#[test]
fn a_request_can_be_taken_back() {
    let mut editor = Editor::new("lsp_cancel");
    editor.open("a.imud", "x = 1\n");
    let uri = quoted(&editor.uri("a.imud"));
    // Both come in one piece, so the server knows of the second before it starts the first.
    let hover = format!(
        r#"{{"jsonrpc":"2.0","id":"h","method":"textDocument/hover","params":{{"textDocument":{{"uri":{uri}}},"position":{{"line":0,"character":0}}}}}}"#
    );
    let cancel = r#"{"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":"h"}}"#;
    let input = editor.child.stdin.as_mut().unwrap();
    let both = [hover.as_str(), cancel].map(|c| format!("Content-Length: {}\r\n\r\n{c}", c.len()));
    input.write_all(both.concat().as_bytes()).unwrap();
    input.flush().unwrap();
    // It has an answer in any case, once.
    let answer = loop {
        let message = editor.receive();
        if message.get("id").text() == Some("h") {
            break message;
        }
    };
    let code = answer.get("error").get("code");
    assert!(*code == Json::Number(-32800.0) || answer.get("result") != &Json::Null);
    assert_eq!(editor.ask("shutdown", "null"), Json::Null);
}
