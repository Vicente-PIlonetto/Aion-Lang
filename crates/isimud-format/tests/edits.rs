//! What changes while someone writes. `|` is where the cursor is.

use isimud_format::{Edit, import, indent};

fn apply(text: &str, edit: &Edit) -> String {
    format!("{}{}{}", &text[..edit.start], edit.text, &text[edit.end..])
}

/// The text after the character before the cursor was typed. Unchanged without an edit.
fn typed(text: &str) -> String {
    let at = text.find('|').unwrap();
    let text = text.replacen('|', "", 1);
    indent(&text, at).map_or(text.clone(), |edit| apply(&text, &edit))
}

#[track_caller]
fn stays(text: &str) {
    assert_eq!(typed(text), text.replacen('|', "", 1));
}

#[test]
fn what_goes_on_from_a_block_lines_up_with_it() {
    for (above, word) in [
        ("if a", "else"),
        ("if a", "elif b"),
        ("for x in y", "else"),
        ("while a", "else"),
        ("outer: for x in y", "else"),
        ("try", "except e"),
        ("try", "finally"),
    ] {
        let text = format!("fn f():\n    {above}:\n        g()\n        {word}:|\n");
        let wanted = format!("fn f():\n    {above}:\n        g()\n    {word}:\n");
        assert_eq!(typed(&text), wanted);
    }
    assert_eq!(
        typed("if a:\n    if b:\n        c()\n    d()\n    else:|"),
        "if a:\n    if b:\n        c()\n    d()\nelse:"
    );
    assert_eq!(
        typed("if a:\n\tb()\n\n\t# no\n\telse:|"),
        "if a:\n\tb()\n\n\t# no\nelse:"
    );
}

#[test]
fn words_of_other_languages_count_too() {
    let start = "import language.portuguese\n";
    assert_eq!(
        typed(&format!("{start}se a:\n    b()\n    senao:|\n")),
        format!("{start}se a:\n    b()\nsenao:\n")
    );
    assert_eq!(
        typed(&format!("{start}se a:\n    b()\n    senao se c:|\n")),
        format!("{start}se a:\n    b()\nsenao se c:\n")
    );
}

#[test]
fn what_is_in_place_stays() {
    // It is already where it goes.
    stays("if a: b()\nelse:|");
    stays("fn f():\n    if a:\n        b()\n    else:|");
    // An `else` of a `match` is inside it.
    stays("match a:\n    1: b()\n    else:|");
    stays("x = match a:\n    1: b()\n    else:|");
    stays("if c:\n    match a:\n        1: b()\n        else:|");
    // Nothing that it could go on from.
    stays("fn f():\n    else:|");
    // It is not the end of a line, or not code.
    stays("if a:\n    b()\n    else:| c()");
    stays("if a:\n    # else:|");
    stays("if a:\n    b(\"\n    else:|");
    stays("if a:\n    b = {\n    else:|");
    stays("levelDefine: low\nfn main() {\n    if a {\n        else:|\n");
    stays("|");
    stays("x: int|");
}

#[test]
fn the_line_after_the_end_of_a_block_is_outside() {
    for word in [
        "return",
        "return [\n        1,\n    ]",
        "pass",
        "break",
        "continue",
        "raise \"a\"",
    ] {
        let text = format!("if a:\n    {word}  # b\n    |\n");
        assert_eq!(typed(&text), format!("if a:\n    {word}  # b\n\n"));
    }
    assert_eq!(
        typed("fn f():\r\n    if a:\r\n        return\r\n        |b()"),
        "fn f():\r\n    if a:\r\n        return\r\n    b()"
    );
    stays("if a:\n    b()\n    |");
    stays("return\n|");
    stays("if a: return 1\n|");
    stays("fn f():\n    return match a:\n        |");
    stays("fn f():\n    return [\n    |");
    stays("if a:\n    return\n    # why\n    |");
    stays("if a:\n    return\n  |");
}

#[track_caller]
fn imported(text: &str, wanted: &str) {
    let edit = import(text, "io").expect("it is not there");
    assert_eq!(apply(text, &edit), wanted);
}

#[test]
fn an_import_goes_after_the_others() {
    imported(
        "import lib\n\nx = 1\n",
        "import lib\nimport std.io\n\nx = 1\n",
    );
    imported("import lib # a", "import lib # a\nimport std.io");
    imported(
        "import lib\r\nx = 1\r\n",
        "import lib\r\nimport std.io\r\nx = 1\r\n",
    );
    imported(
        "import a.{\n    b,\n}\nb()\n",
        "import a.{\n    b,\n}\nimport std.io\nb()\n",
    );
    imported(
        "import language.portuguese\n\nescreva(1)\n",
        "import language.portuguese\nimporte std.io\n\nescreva(1)\n",
    );
    imported(
        "import std.io as files\n",
        "import std.io as files\nimport std.io\n",
    );
    imported(
        "import std.io.{read}\n",
        "import std.io.{read}\nimport std.io\n",
    );
}

#[test]
fn the_first_import_goes_above_the_code() {
    imported("x = 1\n", "import std.io\n\nx = 1\n");
    imported("\u{feff}x = 1\n", "\u{feff}import std.io\n\nx = 1\n");
    imported(
        "# Of f.\nfn f(): pass\n",
        "import std.io\n\n# Of f.\nfn f(): pass\n",
    );
    imported(
        "# A file.\n\nx = 1\n",
        "# A file.\n\nimport std.io\n\nx = 1\n",
    );
    imported(
        "#!/usr/bin/env isimud\nx = 1\n",
        "#!/usr/bin/env isimud\n\nimport std.io\n\nx = 1\n",
    );
    imported(
        "levelDefine: low\n\nfn main() {}\n",
        "levelDefine: low\n\nimport std.io\n\nfn main() {}\n",
    );
    imported(
        "levelDefine: low\nfn main() {}\n",
        "levelDefine: low\n\nimport std.io\n\nfn main() {}\n",
    );
    imported(
        "levelDefine: low\n/* a\n\nb */\nfn main() {}\n",
        "levelDefine: low\n\nimport std.io\n\n/* a\n\nb */\nfn main() {}\n",
    );
}

#[test]
fn an_import_that_is_there_is_not_repeated() {
    assert_eq!(import("import std.io\nx = 1\n", "io"), None);
    assert_eq!(import("import lib\nimport std.io\n", "io"), None);
}
