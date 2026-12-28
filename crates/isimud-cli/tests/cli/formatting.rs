//! `isimud fmt`.

use crate::*;

const UGLY: &str = "levelDefine: high\nif  true :\n  println( 1 )\n";
const NICE: &str = "levelDefine: high\nif true:\n    println(1)\n";

#[test]
fn a_project_is_formatted() {
    let test = "format_project";
    let files = [
        ("isimud.toml", "[package]\nname = \"shop\"\n"),
        ("src/main.imud", UGLY),
        ("src/fine.imud", NICE),
        ("tests/one.imud", UGLY),
        ("other/two.imud", UGLY),
    ];
    let out = with_files(test, &files, &["fmt", "--check"]);
    let text = "src/main.imud is not formatted\ntests/one.imud is not formatted\n";
    assert_eq!(stdout(&out).replace('\\', "/"), text, "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(1));

    let dir = workdir_of(test);
    let read = |file: &str| fs::read_to_string(dir.join(file)).unwrap();
    assert_eq!(read("src/main.imud"), UGLY);
    let out = isimud(&dir, &["fmt"]);
    let text = "Formatted src/main.imud\nFormatted tests/one.imud\n";
    assert_eq!(stdout(&out).replace('\\', "/"), text, "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(read("src/main.imud"), NICE);
    assert_eq!(read("tests/one.imud"), NICE);
    assert_eq!(read("other/two.imud"), UGLY);

    let out = isimud(&dir, &["fmt", "--check"]);
    assert_eq!(stdout(&out), "");
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn a_file_with_errors_stays_and_the_others_do_not() {
    let test = "format_errors";
    let broken = "levelDefine: high\nif  true\n  println( 1 )\n";
    let files = [("t/a.imud", broken), ("t/b.imud", UGLY)];
    let out = with_files(test, &files, &["fmt", "t"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("a.imud:"), "{}", stderr(&out));
    let dir = workdir_of(test);
    assert_eq!(fs::read_to_string(dir.join("t/a.imud")).unwrap(), broken);
    assert_eq!(fs::read_to_string(dir.join("t/b.imud")).unwrap(), NICE);
}

#[test]
fn an_editor_can_format_what_is_not_saved() {
    let dir = workdir("format_stdin");
    let out = isimud_with_input(&dir, &["fmt", "--stdin"], UGLY);
    assert_eq!(stdout(&out), NICE, "{}", stderr(&out));
    let out = isimud_with_input(&dir, &["fmt", "--stdin"], NICE);
    assert_eq!(stdout(&out), NICE);
    let out = isimud_with_input(&dir, &["fmt", "--stdin"], "a = (");
    assert_eq!(stdout(&out), "");
    assert_eq!(out.status.code(), Some(1));
}
