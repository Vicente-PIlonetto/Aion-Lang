//! Enums.

use super::*;

#[test]
fn enums_can_be_used_across_modules() {
    let files = [
        (
            "main.aion",
            "import state
            import state.{Light, next}
            struct Lamp { light: Light, last: state.Light }
            fn main() {
                var lamp = Lamp(light: Light.Off, last: state.Light.On(3))
                lamp.light = next(lamp.light)
                match lamp.light { On(n) => println(n), Off => println(\"off\") }
                match state.next(lamp.last) { On(n) => println(n), Off => println(\"off\") }
            }",
        ),
        (
            "state.aion",
            "public enum Light { Off, On(level: int) }
            public fn Light next(l: Light) {
                match l { Off => return Light.On(1), On(_) => return Light.Off }
            }",
        ),
    ];
    let out = with_files("enum_modules", &files, &["run", "main.aion"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "1\noff\n");
}

#[test]
fn strings_in_enums_are_freed_exactly_once() {
    let text = r#"struct Tag { text: string, n: int }
    enum Token { Word(text: string), Pair(a: string, tag: Tag), End }
    fn main() {
        var t = Token.Word("w{1}")
        for i in 0..5 {
            let copy = t
            match copy {
                Word(s) => t = Token.Pair(s + "{i}", Tag(text: s, n: i))
                Pair(a, tag) => {
                    if tag.n == 2 { continue }
                    t = Token.Word(a + tag.text)
                }
                End => {}
            }
            if i == 3 { break }
        }
        println(text(t))
        println(text(Token.End) + text(Token.Pair("p{2}", Tag(text: "q{3}", n: 0))))
        text(Token.Word("dropped{4}"))
        Token.Word("dropped{5}")
        match "a{1}" + "b" { "a1b" => println("same"); else => println("other") }
        t = Token.End
    }
    fn string text(t: Token) {
        match t {
            Word(s) => return s
            Pair(a, _) => return a + "!"
            End => return "end"
        }
    }"#;
    assert_eq!(
        output_without_leaks("enum_leaks", text),
        "w10w12!\nendp2!\nsame\n"
    );
}
