//! Tests of `isimud complete`. In the texts, `|` is the place to complete.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

fn workdir(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("complete-{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn lines_at(dir: &Path, text: &str) -> Vec<String> {
    let (before, after) = text.split_once('|').unwrap();
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
    let mut child = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(dir)
        .args(["complete", "main.imud", "--stdin", "--at"])
        .arg(format!("{line}:{column}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all((before.to_string() + after).as_bytes())
        .unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let errors = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{text}\n{errors}");
    let text = String::from_utf8(out.stdout).unwrap();
    text.lines().map(str::to_string).collect()
}

fn part<'a>(line: &'a str, name: &str) -> &'a str {
    let start = line.find(&format!("\"{name}\":\"")).unwrap() + name.len() + 4;
    line[start..].split('"').next().unwrap()
}

/// What is offered besides keywords, types and the functions of the language, each as
/// `label: detail`.
fn own(dir: &Path, text: &str) -> Vec<String> {
    lines_at(dir, text)
        .iter()
        .filter(|line| !matches!(part(line, "kind"), "keyword" | "type"))
        .filter(|line| {
            !matches!(
                part(line, "label"),
                "assert" | "build" | "len" | "print" | "println" | "type_name"
            )
        })
        .map(|line| {
            let detail = part(line, "detail");
            let label = part(line, "label");
            if detail.is_empty() {
                label.to_string()
            } else {
                format!("{label}: {detail}")
            }
        })
        .collect()
}

fn labels(text: &str) -> Vec<String> {
    // Nothing is written there, so all tests can share it.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("complete-labels");
    fs::create_dir_all(&dir).unwrap();
    lines_at(&dir, text)
        .iter()
        .map(|line| part(line, "label").to_string())
        .collect()
}

fn has(text: &str, wanted: &[&str], unwanted: &[&str]) {
    let found = labels(text);
    for name in wanted {
        assert!(
            found.iter().any(|f| f == name),
            "`{name}` is missing in {text}\n{found:?}"
        );
    }
    for name in unwanted {
        assert!(
            !found.iter().any(|f| f == name),
            "`{name}` is offered in {text}\n{found:?}"
        );
    }
}

#[test]
fn offers_what_is_in_scope() {
    let dir = workdir("scope");
    let text = "levelDefine: medium\nimport std.io\nfn int twice(x: int) { return x * 2 }\n\
                fn main() {\n    let count = 3\n    if count > 1 { let inner = 1.5; println(inner) }\n    \
                let name = c|\n    let later = 1\n}\n";
    assert_eq!(
        own(&dir, text),
        ["count: int", "io", "twice: fn int twice(x: int)"]
    );
    // At the high level, types come from the values.
    let text = "fn half(x): return x / 2\ntotal = 1.5\nnames = [\"a\"]\nfor name in names:\n    print(|)\n";
    assert_eq!(
        own(&dir, text),
        [
            "half: fn half(x)",
            "name: string",
            "names: list[string]",
            "total: float"
        ]
    );
}

const TYPES: &str = "levelDefine: medium\nstruct Point { x: int, y: float }\n\
                     enum Shape { Empty, Circle(center: Point, radius: float) }\n";

#[test]
fn offers_members() {
    let dir = workdir("members");
    let own_in = |body: &str| own(&dir, &format!("{TYPES}fn main() {{\n{body}\n}}\n"));
    let fields = ["x: int", "y: float"];
    assert_eq!(own_in("var p = Point(x: 1, y: 2.0)\np.|"), fields);
    assert_eq!(own_in("var p = Point(x: 1, y: 2.0)\np.| = 3"), fields);
    assert_eq!(own_in("var p = Point(x: 1, y: 2.0)\nif p.| "), fields);
    assert_eq!(own_in("var p = Point(x: 1, y: 2.0)\nprintln(p.|"), fields);
    assert_eq!(
        own_in("var p = [Point(x: 1, y: 2.0)]\nprintln(p[0].|)"),
        fields
    );
    assert_eq!(
        own_in("var p = [Point(x: 1, y: 2.0)]\np[0].|\nlet z = 1"),
        fields
    );
    assert_eq!(own_in("let p = Point(|)"), fields);
    let variants = ["Circle: Circle(center: Point, radius: float)", "Empty"];
    assert_eq!(own_in("let s = Shape.|"), variants);
    assert_eq!(own_in("let s = Shape.Empty\nmatch s {\n|\n}"), variants);
    assert_eq!(
        own_in("let s = Shape.Empty\nmatch s {\nEmpty => {}\nC| => {}\n}"),
        variants
    );
    let methods = own_in("var list = [1]\nlist.|");
    assert!(
        methods.contains(&"append: append(value: int)".to_string()),
        "{methods:?}"
    );
    assert!(
        methods.contains(&"pop: int pop()".to_string()),
        "{methods:?}"
    );
    assert_eq!(own_in("let n = 1\nn.|"), [] as [&str; 0]);
    // What changes a list needs a variable that can change.
    let reading = [
        "contains: bool contains(value: int)",
        "find: int find(value: int)",
    ];
    assert_eq!(own_in("let list = [1]\nlist.|"), reading);
    assert_eq!(own_in("println([1].|)"), reading);
    // A mistake elsewhere hides nothing.
    assert_eq!(
        own_in("let = 5\nlet p = Point(x: 1, y: 2.0)\nlet q = p.|\nwrong wrong"),
        fields
    );
}

#[test]
fn every_method_offered_exists() {
    let dir = workdir("methods");
    let text = "levelDefine: medium\nfn main() {\nvar list = [1]\nlist.|\n}\n";
    let lines = lines_at(&dir, text);
    assert_eq!(lines.len(), 9);
    for line in lines {
        let args = match part(&line, "label") {
            "insert" => "0, 1",
            _ if line.contains("\"takesValues\":true") => "1",
            _ => "",
        };
        let call = format!("list.{}({args})", part(&line, "label"));
        fs::write(dir.join("t.imud"), text.replace("list.|", &call)).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
            .current_dir(&dir)
            .args(["check", "t.imud"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{call}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn offers_modules_and_what_they_share() {
    let dir = workdir("modules");
    fs::create_dir_all(dir.join("shapes/round")).unwrap();
    fs::create_dir_all(dir.join("notes")).unwrap();
    fs::write(dir.join("notes/readme.txt"), "").unwrap();
    let shapes = "levelDefine: medium\nnamespace shapes.round.circle\npublic fn float area(r: float) { return r }\n\
                  fn hidden() {}\npublic struct Ring { public size: int, secret: int }\n\
                  public fn Ring ring() { return Ring(size: 1, secret: 2) }\n";
    fs::write(dir.join("shapes/round/circle.imud"), shapes).unwrap();
    fs::write(dir.join("tools.imud"), "public fn one(): return 1\n").unwrap();
    fs::write(dir.join("main.imud"), "").unwrap();
    assert_eq!(
        own(&dir, "import |"),
        ["language", "shapes", "std", "tools"]
    );
    assert_eq!(
        own(&dir, "import std.|\nprint(1)\n"),
        [
            "db",
            "env",
            "http",
            "io",
            "javascript",
            "math",
            "memory",
            "net",
            "os",
            "path",
            "process",
            "python",
            "random",
            "string",
            "time",
            "vytra"
        ]
    );
    assert_eq!(own(&dir, "import std.os.|"), ["linux", "windows"]);
    assert_eq!(own(&dir, "import shapes.|"), ["round"]);
    assert_eq!(own(&dir, "import shapes.round.|"), ["circle"]);
    let area = "area: fn area(r: float) -> float";
    let ring = "ring: fn ring() -> shapes.round.circle.Ring";
    let start = "import shapes.round.circle\n";
    assert_eq!(
        own(&dir, &format!("{start}x = circle.|")),
        ["Ring: struct Ring", area, ring]
    );
    assert_eq!(
        own(&dir, &format!("{start}x = circle.ring()\nprint(x.|)")),
        ["size: int"]
    );
    assert_eq!(
        own(&dir, "import shapes.round.circle.{|}"),
        ["Ring: struct Ring", area, ring]
    );
    assert_eq!(
        own(&dir, "import shapes.round.circle.{area, |"),
        ["Ring: struct Ring", area, ring]
    );
    assert_eq!(
        own(&dir, &format!("{start}fn f(r: circle.|): pass")),
        ["Ring: struct Ring"]
    );
    assert_eq!(
        own(&dir, "import tools\nprint(tools.|)"),
        ["one: fn one() -> int"]
    );
    fs::create_dir_all(dir.join("deep/b/c")).unwrap();
    fs::write(dir.join("deep/b/c/d.imud"), "").unwrap();
    assert_eq!(
        own(&dir, "import d|"),
        ["deep", "language", "shapes", "std", "tools"]
    );
    // An import that leads nowhere does not hide the others.
    assert_eq!(
        own(&dir, "import missing\nimport tools\ntools.|"),
        ["one: fn one() -> int"]
    );
}

#[test]
fn offers_types_where_types_go() {
    let start = TYPES;
    has(
        &format!("{start}fn f(p: |) {{}}"),
        &["Point", "Shape", "int", "list"],
        &["true", "f", "let"],
    );
    has(
        &format!("{start}fn f() -> |"),
        &["Point", "void"],
        &["true", "f"],
    );
    has(
        &format!("{start}struct Line {{ a: | }}"),
        &["Point", "i32"],
        &["true", "public"],
    );
    has(
        &format!("{start}fn f() {{ let a: | }}"),
        &["Point", "u128"],
        &["true"],
    );
    has(
        "levelDefine: low\nfn f() { let a: | }",
        &["i32"],
        &["int", "uint", "float"],
    );
    has(
        "levelDefine: low\nfn f(x: i64) { println(x as |) }",
        &["i32"],
        &["int", "x"],
    );
    has("levelDefine: medium\nfn f(x: |) {}", &["int"], &["void"]);
    has(
        "levelDefine: medium\nfn f() -> list[|]",
        &["int"],
        &["void"],
    );
}

#[test]
fn offers_the_keywords_that_fit() {
    has("levelDefine: |", &["high", "low", "medium"], &["fn"]);
    has(
        "|",
        &["import", "fn", "raise", "if", "print"],
        &["let", "throw"],
    );
    has(
        "levelDefine: medium\n|",
        &["import", "fn", "struct"],
        &["let", "if", "raise"],
    );
    has(
        "levelDefine: medium\nfn main() {\n    |\n}",
        &["let", "if", "throw"],
        &["fn", "raise", "pass"],
    );
    has(
        "levelDefine: medium\nfn main() {\n    if true {}\n    el|\n}",
        &["else"],
        &[],
    );
    has(
        "levelDefine: medium\nfn main() { let x = | }",
        &["true"],
        &["let", "if", "not"],
    );
    has("x = |", &["true", "not"], &["if", "for"]);
    has("x = 1\nif x > 0 a|", &["and", "or"], &["if", "x"]);
    has("for x |", &["in"], &["x", "and"]);
    has("levelDefine: medium\nfn f() t|", &["throws"], &[]);
    has(
        "levelDefine: medium\npublic |",
        &["fn", "struct", "enum"],
        &["let"],
    );
    has(
        "levelDefine: medium\nstruct A {\n    |\n}",
        &["public", "fn", "const"],
        &["let", "protected"],
    );
    has(
        "levelDefine: medium\nstruct A { x: int }\nfn main() {\n    A(x: 1).|\n}",
        &["x"],
        &["true"],
    );
}

#[test]
fn offers_nothing_where_nothing_is_known() {
    for text in [
        "x = 1 # com|",
        "x = \"te|xt\"",
        "x = 12|",
        "fn na|",
        "for i|",
        "struct A|",
        "levelDefine: medium\nfn main() { let a| }",
        "levelDefine: medium\nfn main() { let a = 1; a.| }",
        "missing.|",
        "import missing\nmissing.|",
    ] {
        assert_eq!(labels(text), [] as [&str; 0], "{text}");
    }
    // Inside the braces of a text there are values again.
    has("name = 1\nprint(\"a {|} b\")", &["name"], &[]);
}

#[test]
fn survives_every_place_of_the_examples() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/high");
    let entries = fs::read_dir(&examples).unwrap();
    let paths: Vec<_> = entries.map(|entry| entry.unwrap().path()).collect();
    let is_program = |path: &&PathBuf| path.extension().is_some_and(|end| end == "isimud");
    let mut lines = Vec::new();
    for path in paths.iter().filter(is_program) {
        let text = fs::read_to_string(path).unwrap();
        let count = text.lines().count();
        lines.extend((0..count).map(|index| (path, text.clone(), index)));
    }
    let next = AtomicUsize::new(0);
    let places = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |count| count.get().min(8));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((path, text, index)) = lines.get(next.fetch_add(1, Relaxed)) {
                    places.fetch_add(complete_along(path, text, *index), Relaxed);
                }
            });
        }
    });
    let places = places.into_inner();
    assert!(places > 100, "{places}");
}

/// Completes at places of a line, in the whole file and in one that ends there, as when it is
/// written. Returns how many there were.
fn complete_along(path: &Path, text: &str, index: usize) -> usize {
    let line = text.lines().nth(index).unwrap();
    let until: String = text.split_inclusive('\n').take(index).collect();
    let mut places = 0;
    for column in (1..=line.chars().count() + 1).step_by(5) {
        let start: String = line.chars().take(column - 1).collect();
        for text in [text.to_string(), format!("{until}{start}")] {
            let mut open = isimud_driver::OpenFiles::default();
            open.add(path, text);
            let imports = isimud_driver::Imports::default();
            isimud_driver::complete(path, &imports, &open, index + 1, column).unwrap();
            places += 1;
        }
    }
    places
}

#[test]
fn offers_what_maps_have() {
    let dir = workdir("maps");
    let text = "ages = {\"ana\": 30}\nages.|";
    assert_eq!(
        own(&dir, text),
        [
            "clear: clear()",
            "contains: contains(key: string) -> bool",
            "get: get(key: string, otherwise: int) -> int",
            "keys: keys() -> list[string]",
            "remove: remove(key: string)",
            "values: values() -> list[int]",
        ]
    );
}

#[test]
fn offers_types_of_errors() {
    let dir = workdir("errortypes");
    let text =
        "struct NotFound:\n    path: string\ntry: raise NotFound(path: \"a\")\nexcept Not|: pass";
    assert_eq!(own(&dir, text), ["NotFound: struct NotFound"]);
}

#[test]
fn offers_types_before_the_name_of_a_function() {
    let text = "levelDefine: medium\nstruct Point { x: int }\n";
    has(
        &format!("{text}fn | "),
        &["int", "list", "Point", "void"],
        &["println", "true"],
    );
    has(
        &format!("{text}public fn P| make() {{ }}"),
        &["Point"],
        &["println"],
    );
    assert_eq!(labels("fn |"), [] as [&str; 0]);
    has(
        &format!("{text}private |"),
        &["enum", "fn", "struct"],
        &["int"],
    );
}

#[test]
fn offers_what_only_the_low_level_has() {
    let text = "levelDefine: low\nstruct Node { value: i32, next: *Node }\nfn main() {\n\
                var n: Node = Node(value: 1, next: null)\n";
    has(&format!("{text}|\n}}"), &["defer", "unsafe"], &[]);
    has(&format!("{text}n.next = |\n}}"), &["null", "n"], &["defer"]);
    has(
        &format!("{text}unsafe {{ n.next.| }}\n}}"),
        &["value", "next"],
        &[],
    );
    has(
        "levelDefine: medium\nfn main() {\n|\n}",
        &["let"],
        &["defer", "unsafe"],
    );
}

#[test]
fn offers_the_names_of_what_takes_types() {
    let dir = workdir("takes_types");
    let own_in = |text: &str| {
        let start = "enum Maybe[T]:\n    Some(value: T)\n    None\nstruct Box[T]:\n    item: T\n\n";
        own(&dir, &format!("{start}{text}\n"))
    };
    assert_eq!(own_in("m = Maybe.|"), ["None", "Some: Some(value: T)"]);
    assert_eq!(
        own_in("m = Maybe[int].|"),
        ["None", "Some: Some(value: int)"]
    );
    assert_eq!(own_in("b = Box(item: 1)\nprintln(b.|)"), ["item: int"]);
    let found = own_in("m: |");
    assert!(
        found.contains(&"Box: struct Box[T]".to_string()),
        "{found:?}"
    );
    assert!(
        found.contains(&"Maybe: enum Maybe[T]".to_string()),
        "{found:?}"
    );
    let lines = lines_at(&dir, "fn first[T](item: |):\n    return item\n");
    assert!(lines.iter().any(|line| line.contains("\"T\"")), "{lines:?}");
}

#[test]
fn offers_what_threads_need() {
    let dir = workdir("threads");
    let own_in = |text: &str| {
        own(
            &dir,
            &format!("total = Shared(0)\nc = Channel[string]()\n{text}\n"),
        )
    };
    assert_eq!(
        own_in("total.|"),
        ["get: get() -> int", "set: set(value: int)"]
    );
    assert_eq!(
        own_in("c.|"),
        [
            "close: close()",
            "receive: receive() -> string",
            "send: send(value: string)"
        ]
    );
    let labels = |text: &str| -> Vec<String> {
        let lines = lines_at(&dir, text);
        lines
            .iter()
            .map(|line| part(line, "label").to_string())
            .collect()
    };
    let statement = labels("x = 1\n|\n");
    for word in ["async", "await", "lock", "Shared", "Channel"] {
        assert!(
            statement.iter().any(|label| label == word),
            "{word}: {statement:?}"
        );
    }
    let types = labels("fn f(task: |): pass\n");
    assert!(types.iter().any(|label| label == "Task"), "{types:?}");
}

#[test]
fn offers_constants() {
    let dir = workdir("constants");
    let library = "levelDefine: medium\npublic const LIMIT = 3\nconst HIDDEN = 4\n";
    fs::write(dir.join("lib.imud"), library).unwrap();
    let text = "levelDefine: high\nimport lib\nimport lib.{LIMIT}\nconst SIZE = 'a'\n";
    let found = own(&dir, &format!("{text}x = |\n"));
    for wanted in ["SIZE: string", "LIMIT: int"] {
        assert!(found.iter().any(|line| line == wanted), "{found:?}");
    }
    assert_eq!(own(&dir, &format!("{text}x = lib.|\n")), ["LIMIT: int"]);
    has("levelDefine: high\n|", &["const"], &[]);
    has("levelDefine: low\n|", &["const"], &[]);
    has("levelDefine: medium\npublic |", &["const"], &[]);
    has("levelDefine: medium\nconst |", &["fn"], &["const"]);
    has("levelDefine: high\nfn f():\n    |", &["for"], &["const"]);
}

#[test]
fn offers_the_parts_of_a_field() {
    let text = "levelDefine: high\nstruct P:\n    x: int\np = P(x: 1)\n";
    let dir = workdir("fields");
    let found = own(
        &dir,
        &format!("{text}for f in fields(p):\n    println(f.|)\n"),
    );
    assert_eq!(found, ["name: string", "value: int"]);
    has(&format!("{text}x = |\n"), &["type_name"], &["fields"]);
    has(&format!("{text}for f in |\n"), &["fields"], &[]);
}

#[test]
fn reserved_words_come_in_the_language_of_the_file() {
    let dir = workdir("languages");
    let found = lines_at(&dir, "import language.portuguese\n|\n").join("\n");
    for word in ["fn", "senao se", "enquanto"] {
        assert!(found.contains(word), "{word}\n{found}");
    }
    assert!(!found.contains("while"), "{found}");
    let found = lines_at(&dir, "import language.|\n").join("\n");
    assert!(
        found.contains("portuguese") && found.contains("spanish"),
        "{found}"
    );
}
