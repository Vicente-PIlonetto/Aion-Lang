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
