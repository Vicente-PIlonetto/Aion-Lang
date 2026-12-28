//! `std.vytra` without a window. `scripts/test/vytra.sh` presses the keys of a real one.

use super::library::assert_levels;
use super::*;

const COUNTER: &str = r#"levelDefine: high
import std.vytra

class Counter(vytra.View):
    count: int = 0
    name: string = ""
    sent: list[string] = []

    fn add(self, by: int):
        self.count += by
        if self.count == 3: raise "too many"

    fn send(self): self.sent.append(self.name)

    fn view(self):
        lines = [vytra.text(line, muted: true) for line in self.sent]
        return vytra.column([
            vytra.title("Counter"),
            vytra.card("Clicks", [
                vytra.text("Clicked {self.count} times"),
                vytra.row([
                    vytra.button("Add", click: fn(): self.add(1), primary: true),
                    vytra.button("Zero", click: fn(): self.count = 0, enabled: self.count > 0),
                ]),
            ]),
            vytra.field("Name", self.name, fn(x): self.name = x).on_enter(fn(): self.send()),
            vytra.column(lines),
        ])

"#;

fn run_counter(test: &str, text: &str) -> Output {
    let text = format!("{COUNTER}{text}");
    with_files(test, &[("t.aion", &text)], &["run", "t.aion"])
}

fn shows(test: &str, text: &str, wanted: &str) {
    let out = run_counter(test, text);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), wanted);
}

#[test]
fn a_view_is_shown_again_after_each_action() {
    let text = r#"screen = vytra.Screen(Counter())
screen.click("Add")
screen.click("Add")
screen.write_in("Name", "Ana \"x\"")
screen.enter("Name")
println(screen.texts())
screen.click("Zero")
println(screen.texts()[2])
"#;
    shows(
        "vytra_screen",
        text,
        "[\"Counter\", \"Clicks\", \"Clicked 2 times\", \"Add\", \"Zero\", \"Name\", \"Ana \\\"x\\\"\"]\nClicked 0 times\n",
    );
}

#[test]
fn what_a_person_could_not_do_is_an_error() {
    let text = r#"screen = vytra.Screen(Counter())
for label in ["Zero", "None"]:
    try: screen.click(label)
    except e: println(e)
try: screen.write_in("Add", "x")
except e: println(e)
for i in range(3):
    try: screen.click("Add")
    except e: println(e)
"#;
    shows(
        "vytra_errors",
        text,
        "the button \"Zero\" is disabled\nthe window has no button \"None\"\nthe window has no field \"Add\"\ntoo many\n",
    );
}

#[test]
fn a_window_that_cannot_open_says_why() {
    let text = "try: vytra.run(\"Counter\", Counter(), theme: \"pink\")\nexcept e: println(e)\ntry: vytra.run(\"Counter\", Counter(), width: 0)\nexcept e: println(e)\n";
    shows(
        "vytra_options",
        text,
        "there is no theme \"pink\": use `auto`, `dark`, `light` or `oled`\na window needs a width and a height\n",
    );
}

#[test]
fn all_levels_have_views() {
    let body = |int: &str, end: &str| {
        format!(
            "import std.string
import std.vytra

class Counter(vytra.View) {{
    count: {int} = 0

    fn vytra.Element view(self) {{
        return vytra.card(\"Counter\", [
            vytra.text(\"Clicked {{self.count}} times\"),
            vytra.button(\"Add\", click: fn() {{ self.count += 1{end} }}),
        ]){end}
    }}
}}

fn main() throws {{
    let screen{} = vytra.Screen(Counter()){end}
    screen.click(\"Add\"){end}
    println(\"{{screen.texts()}}\"){end}
}}
",
            if end.is_empty() { "" } else { ": vytra.Screen" }
        )
    };
    let high = "import std.vytra

class Counter(vytra.View):
    count: int = 0

    fn view(self):
        return vytra.card(\"Counter\", [
            vytra.text(\"Clicked {self.count} times\"),
            vytra.button(\"Add\", click: fn(): self.count += 1),
        ])

screen = vytra.Screen(Counter())
screen.click(\"Add\")
println(screen.texts())
";
    let shown = "[\"Counter\", \"Clicked 1 times\", \"Add\"]\n";
    assert_levels(
        "vytra_levels",
        [
            ("high", high, shown),
            ("medium", &body("int", ""), shown),
            ("low", &body("i64", ";"), shown),
        ],
    );
}

const COMPONENTS: &str = r#"levelDefine: high
import std.vytra

class Settings(vytra.View):
    part: int = 0
    tab: int = 0
    is_loud: bool = false
    color: int = 1
    notes: string = ""
    is_asking: bool = false
    said: list[string] = []
    path: string = ""

    fn open(self): self.path = vytra.choose_file(["png", "jpg"])

    fn view(self):
        parts = [
            vytra.tabs(["Sound", "Look"], self.tab, fn(i): self.tab = i, [
                vytra.checkbox("Loud", self.is_loud, fn(is_on): self.is_loud = is_on),
            ] if self.tab == 0 else [
                vytra.choice("Color", ["Red", "Green"], self.color, fn(i): self.color = i),
            ]),
            vytra.field("Notes", self.notes, fn(x): self.notes = x, lines: 3),
            vytra.items([
                vytra.item("Ana", "ana.txt", end: "2 KB", selected: true).on_click(fn(): self.said.append("ana")),
                vytra.item("Bia"),
            ]),
            vytra.row([vytra.badge("New", accent: true), vytra.badge("Old")]),
            vytra.progress("Copying", 0.25),
            vytra.loading("Reading"),
            vytra.button("Delete", click: fn(): self.is_asking = true).tip("There is no way back"),
            vytra.button("Open", click: fn(): self.open()),
            vytra.text("{self.is_loud} {self.color} {self.said} {self.path}"),
        ]
        if self.is_asking:
            parts.append(vytra.modal("Delete it?", [
                vytra.button("Yes", click: fn(): self.said.append("yes")),
            ], fn(): self.is_asking = false))
        for text in self.said:
            parts.append(vytra.toast(text, fn(): self.said.remove(0)))
        return vytra.sidebar(["Home", "About"], self.part, fn(i): self.part = i, parts)

"#;

fn components(test: &str, text: &str, wanted: &str) {
    let text = format!("{COMPONENTS}{text}");
    let out = with_files(test, &[("t.aion", &text)], &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), wanted);
}

#[test]
fn every_component_does_what_a_person_would() {
    let text = r#"screen = vytra.Screen(Settings())
screen.check("Loud", true)
screen.choose("Look")
screen.choose("Green")
screen.choose("Red")
screen.choose("About")
screen.click("Ana")
screen.click("Delete")
screen.click("Yes")
println("Delete it?" in screen.texts(), "yes" in screen.texts())
screen.close("Delete it?")
println("Delete it?" in screen.texts())
screen.close("ana")
println("true 0 [\"yes\"] " in screen.texts())
"#;
    components("vytra_components", text, "true true\nfalse\ntrue\n");
}

#[test]
fn a_test_says_which_file_was_chosen() {
    let text = r#"screen = vytra.Screen(Settings())
screen.choose_next("/tmp/cat.png")
screen.click("Open")
println("false 1 [] /tmp/cat.png" in screen.texts())
try: screen.click("Open")
except e: println(e)
"#;
    components(
        "vytra_files",
        text,
        "true\nthere is no window to choose a file in\n",
    );
}

#[test]
fn what_is_not_there_cannot_be_used() {
    let text = r#"screen = vytra.Screen(Settings())
for label in ["Blue", "Bia"]:
    try: screen.choose(label)
    except e: println(e)
try: screen.click("Bia")
except e: println(e)
try: screen.close("Nothing")
except e: println(e)
"#;
    components(
        "vytra_components_errors",
        text,
        "the window has nothing to choose \"Blue\" in\nthe window has nothing to choose \"Bia\" in\nnothing happens when the item \"Bia\" is pressed\nthe window has nothing \"Nothing\" to close\n",
    );
}

#[test]
fn a_thread_can_ask_the_window_to_show_what_is_new() {
    let text = r#"levelDefine: high
import std.vytra

fn work(done: Shared[int]):
    for i in range(3):
        lock n in done: n += 1
        vytra.refresh()

class Work(vytra.View):
    done: Shared[int]
    fn init(self): self.done = Shared(0)
    fn view(self): return vytra.progress("Working", self.done.get() / 3)

app = Work()
await async work(app.done)
screen = vytra.Screen(app)
println(screen.texts(), app.done.get())
"#;
    let out = with_files("vytra_refresh", &[("t.aion", text)], &["run", "t.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "[\"Working\"] 3\n");
}
