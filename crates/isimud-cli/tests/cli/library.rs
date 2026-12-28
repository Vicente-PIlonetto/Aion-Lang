//! The standard library.

use super::*;

/// Runs a program for each level, each with what it prints.
pub(crate) fn assert_levels(test: &str, programs: [(&str, &str, &str); 3]) {
    for (level, text, expected) in programs {
        let text = format!("levelDefine: {level}\n{text}");
        let out = with_files(
            &format!("{test}_{level}"),
            &[("t.imud", &text)],
            &["run", "t.imud"],
        );
        assert_eq!(stdout(&out), expected, "{level}: {}", stderr(&out));
        assert_eq!(out.status.code(), Some(0), "{level}: {}", stderr(&out));
    }
}

#[test]
fn lines_are_read_from_the_keyboard() {
    let text = "levelDefine: high\nimport std.io\nprint(\"Name: \")\nname = io.read_line()\n\
                println(\"<{name}>\")\ncount = 0\ntry:\n    loop:\n        println(io.read_line())\n        \
                count += 1\nexcept error:\n    println(\"{count} {error}\")\n";
    let input = "José\r\n\nlong ".to_string() + &"x".repeat(5000);
    let out = run_with_input("readline", text, input.as_bytes());
    let expected = format!(
        "Name: <José>\n\nlong {}\n2 there is no more input\n",
        "x".repeat(5000)
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    let out = run_with_input("readline", text, b"a\n\xff\xfe\n");
    assert_eq!(stdout(&out), "Name: <a>\n0 the input is not UTF-8 text\n");
}

#[test]
fn files_are_written_and_read() {
    let text = r#"levelDefine: low
import std.io.{read_file, read_lines, write_file, append_file}
import std.string
fn main() throws {
    write_file("ação.txt", "one\r\n\ntwo\0{1}");
    append_file("ação.txt", "\nthree\n");
    append_file("new.txt", "x");
    println(read_file("new.txt"));
    let lines: list[string] = read_lines("ação.txt");
    println(lines);
    println(read_file("ação.txt") == "one\r\n\ntwo\0{1}\nthree\n");
    write_file("ação.txt", "");
    println(read_lines("ação.txt"));
    println(read_file("ação.txt") == "");
    var more: list[string] = read_lines("new.txt");
    more.append("y");
    println(more);
}
"#;
    let out = with_files("files", &[("a.imud", text)], &["run", "a.imud"]);
    assert_eq!(
        stdout(&out),
        "x\n[\"one\", \"\", \"two\\01\", \"three\"]\ntrue\n[]\ntrue\n[\"x\", \"y\"]\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn problems_with_files_are_errors() {
    let text = "levelDefine: high\nimport std.io\nfor path in [\"none.txt\", \"bad.txt\", \"a\\0b\"]:\n    \
                try: println(io.read_file(path))\n    except error: println(error)\n\
                try: io.write_file(\"none/a.txt\", \"\")\nexcept error: println(error)\n\
                try: io.read_file(\".\")\nexcept: println(\"a directory\")\n\
                io.read_lines(\"none.txt\")\n";
    let dir = workdir("fileerrors");
    fs::write(dir.join("a.imud"), text).unwrap();
    fs::write(dir.join("bad.txt"), b"a\xc3(").unwrap();
    let out = isimud(&dir, &["run", "a.imud"]);
    assert_eq!(
        stdout(&out),
        "cannot read \"none.txt\": No such file or directory\n\
         cannot read \"bad.txt\": it is not UTF-8 text\n\
         cannot read \"a\\0b\": a path cannot contain a zero byte\n\
         cannot write \"none/a.txt\": No such file or directory\na directory\n"
    );
    assert_eq!(
        stderr(&out),
        "unhandled error: cannot read \"none.txt\": No such file or directory at a.imud:10:1\n"
    );
    assert_eq!(out.status.code(), Some(101));
}

#[test]
fn folders_are_listed_and_files_deleted() {
    let text = r#"levelDefine: high
import std.io
for name in ["b.txt", "ção.txt", "a.txt", "ab"]:
    io.write_file("notes/" + name, "")
print(io.list_folder("notes"))
print(io.list_folder("notes/"))
io.delete_file("notes/ção.txt")
print(io.list_folder("notes/inner"))
print(len(io.list_folder(".")))
for path in ["none", "", "a\0b"]:
    try: print(io.list_folder(path))
    except error: println(error)
    try: io.delete_file(path)
    except error: println(error)
try: io.list_folder("a.imud")
except: println("not a folder")
try: io.delete_file("notes/inner")
except: println("a folder stays")
println(io.list_folder("notes"))
"#
    .replace("print(io", "println(io")
    .replace("print(len", "println(len");
    let dir = workdir("folders");
    fs::create_dir_all(dir.join("notes/inner")).unwrap();
    fs::write(dir.join("a.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "a.imud"]);
    let all = "[\"a.txt\", \"ab\", \"b.txt\", \"inner\", \"ção.txt\"]";
    let missing = "No such file or directory";
    assert_eq!(
        stdout(&out),
        format!(
            "{all}\n{all}\n[]\n2\n\
             cannot list \"none\": {missing}\ncannot delete \"none\": {missing}\n\
             cannot list \"\": {missing}\ncannot delete \"\": {missing}\n\
             cannot list \"a\\0b\": a path cannot contain a zero byte\n\
             cannot delete \"a\\0b\": a path cannot contain a zero byte\n\
             not a folder\na folder stays\n[\"a.txt\", \"ab\", \"b.txt\", \"inner\"]\n"
        ),
        "{}",
        stderr(&out)
    );
}

#[test]
fn text_is_converted_to_numbers() {
    let text = r#"levelDefine: high
for text in ["42", " -7\n", "+3", "", "-", "4 2", "1.5", "9223372036854775807", "-9223372036854775808", "9223372036854775808", "99999999999999999999", "x\0", "7\0"]:
    try: println(int(text))
    except error: println(error)
for text in ["0", "255", "256", "-1", "-0"]:
    try: println(u8(text))
    except error: println(error)
try: println(u64("18446744073709551615"))
except: pass
try: println(i8("-129"))
except error: println(error)
for text in ["1.5", " 2 ", "-1e3", ".5", "5.", "1e999", "inf", "-inf", "nan", "0x10", "e5", "", "1,5", "infinity", "1e", "1.2.3"]:
    try: println(float(text))
    except error: println(error)
"#;
    let out = with_files("parse", &[("a.imud", text)], &["run", "a.imud"]);
    let bad = |text: &str, ty: &str| format!("cannot convert \"{text}\" to `{ty}`");
    let mut expected: Vec<String> = ["42", "-7", "3"].map(String::from).to_vec();
    expected.extend(["", "-", "4 2", "1.5"].map(|text| bad(text, "int")));
    expected.extend(["9223372036854775807", "-9223372036854775808"].map(String::from));
    expected.extend(
        [
            "9223372036854775808",
            "99999999999999999999",
            "x\\0",
            "7\\0",
        ]
        .map(|text| bad(text, "int")),
    );
    expected.extend(["0", "255"].map(String::from));
    expected.extend(["256", "-1"].map(|text| bad(text, "u8")));
    expected.extend(["0", "18446744073709551615"].map(String::from));
    expected.push(bad("-129", "i8"));
    expected.extend(
        [
            "1.5", "2.0", "-1000.0", "0.5", "5.0", "inf", "inf", "-inf", "nan",
        ]
        .map(String::from),
    );
    expected.extend(
        ["0x10", "e5", "", "1,5", "infinity", "1e", "1.2.3"].map(|text| bad(text, "float")),
    );
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected.join("\n") + "\n");
    let out = with_files(
        "parseplace",
        &[("a.imud", "levelDefine: high\nprintln(1 + int(\"a\"))\n")],
        &["run", "a.imud"],
    );
    assert_eq!(
        stderr(&out),
        "unhandled error: cannot convert \"a\" to `int` at a.imud:2:13\n"
    );
}

#[test]
fn the_library_frees_what_it_uses() {
    let dir = workdir("ioleaks");
    let path = dir.join("f.txt").to_str().unwrap().replace('\\', "/");
    let text = r#"import std.io
    fn main() throws {
        let path = "PATH"
        for i in 0..5 {
            io.write_file(path, "a{i}\nb{i}")
            io.append_file(path, "c{i}")
            print(io.read_file(path) + "\n")
            println(io.read_lines(path))
            try { println("x{i}" + io.read_file("none{i}")) } catch { }
            try { io.write_file("none/{i}", "a{i}") } catch error { print("") }
            try { println(["y{i}", string(int("z{i}"))]) } catch { }
            try { println(float("{i}.5") + float("q{i}")) } catch { }
            try { println(int("{i}") + int("-{i}")) } catch { }
            try { io.read_line() } catch { }
            try { println(len(io.list_folder("none{i}"))) } catch { }
            try { io.delete_file("none{i}") } catch { }
            if len(io.list_folder("FOLDER")) == 0 { println("empty") }
        }
        io.delete_file(path)
    }"#
    .replace("FOLDER", &dir.to_str().unwrap().replace('\\', "/"))
    .replace("PATH", &path);
    let rounds = [0, 1, 2, 3, 4];
    let expected = rounds
        .map(|i| format!("a{i}\nb{i}c{i}\n[\"a{i}\", \"b{i}c{i}\"]\n0\n"))
        .concat();
    assert_eq!(output_without_leaks("ioleaks_run", &text), expected);
}

#[test]
fn the_name_std_belongs_to_the_library() {
    let error = |files: &[(&str, &str)]| {
        let out = with_files("stdname", files, &["check", files[0].0]);
        assert_eq!(out.status.code(), Some(1));
        stderr(&out).lines().next().unwrap().to_string()
    };
    assert_eq!(
        error(&[("a.imud", "import std.nothing\n")]),
        "error: the standard library has no module `std.nothing`"
    );
    assert_eq!(
        error(&[("a.imud", "import std\n"), ("std.imud", "")]),
        "error: the standard library has no module `std`"
    );
    assert_eq!(
        error(&[(
            "std/io.imud",
            "levelDefine: high\nnamespace std.io\nprintln(1)\n"
        )]),
        "error: the namespace `std` belongs to the standard library"
    );
    assert_eq!(
        error(&[(
            "a.imud",
            "levelDefine: high\nimport std.io\nio.read_file(1)\n"
        )]),
        "error: expected `string`, found `int`"
    );
    assert_eq!(
        error(&[(
            "a.imud",
            "levelDefine: high\npublic fn f(a: string) -> string throws;\n"
        )]),
        "error: high-level functions do not declare that they can fail"
    );
    assert_eq!(
        error(&[(
            "a.imud",
            "levelDefine: medium\npublic fn string f(a: string) throws;\n"
        )]),
        "error: `f` is declared here, but nothing defines it"
    );
    // What the library reads can fail.
    assert_eq!(
        error(&[(
            "a.imud",
            "levelDefine: medium\nimport std.io\nfn main() { println(io.read_line()) }\n"
        )]),
        "error: `read_line` can fail, but nothing handles its error"
    );
    assert_eq!(
        error(&[(
            "a.imud",
            "levelDefine: medium\nfn main() { println(int(\"1\")) }\n"
        )]),
        "error: a string may not hold a number, and nothing handles that error"
    );
}

#[test]
fn the_string_library_works() {
    let text = r#"levelDefine: high
import std.string
import std.string.{find, slice}
println(string.length("ação 😀"))
println("{find("ação ação", "ão")} {find("abc", "d")} {find("abc", "")} {find("aab", "ab")}")
println("{string.contains("abc", "bc")} {string.starts_with("abc", "ab")} {string.ends_with("abc", "ab")}")
println("{string.starts_with("a", "abc")} {string.ends_with("a", "abc")} {string.ends_with("a", "")}")
println([slice("ação", 1, 3), slice("ação", 3, 99), slice("ação", -5, 1), slice("ação", 3, 1), slice("ação", 9, 12), slice("", 0, 1)])
println([string.split("a,b,,c", ","), string.split("", ","), string.split("a, b", ", "), string.split("né😀", ""), string.split("", "")])
println([string.join(["a", "b", "é"], "--"), string.join(["x"], ","), string.join(string.split("", ""), ",")])
println([string.replace("banana", "an", "AN"), string.replace("aaa", "a", ""), string.replace("abc", "", "x"), string.replace("aaa", "aa", "b")])
println([string.trim("  a b \n\t"), string.trim(" \r\n"), string.trim("")])
println("{string.upper("coração, straße ÿ ñ 😀 ελλάς жук ż")} {string.lower("ÉÇÃ ŻÓŁĆ ΆΣ ЖЁ İ")}")
"#;
    let out = with_files("stringlib", &[("a.imud", text)], &["run", "a.imud"]);
    let expected = "6\n2 -1 0 1\ntrue true false\nfalse false true\n\
        [\"çã\", \"o\", \"a\", \"\", \"\", \"\"]\n\
        [[\"a\", \"b\", \"\", \"c\"], [\"\"], [\"a\", \"b\"], [\"n\", \"é\", \"😀\"], []]\n\
        [\"a--b--é\", \"x\", \"\"]\n[\"bANANa\", \"\", \"abc\", \"ba\"]\n[\"a b\", \"\", \"\"]\n\
        CORAÇÃO, STRAßE Ÿ Ñ 😀 ΕΛΛΆΣ ЖУК Ż éçã żółć άσ жё İ\n";
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);
}

#[test]
fn a_program_reads_its_arguments() {
    let high = "levelDefine: high\nimport std.env\nprintln(env.args())\n";
    let low = "levelDefine: low\nimport std.env\nimport std.string\nfn main() {\n    for arg in env.args() { println(arg); }\n}\n";
    let args = [
        "run",
        "a.imud",
        "one",
        "--two",
        "tr\u{ea}s \u{65e5}",
        "",
        "-",
    ];
    let out = with_files("arguments", &[("a.imud", high)], &args);
    assert_eq!(
        stdout(&out),
        "[\"one\", \"--two\", \"tr\u{ea}s \u{65e5}\", \"\", \"-\"]\n",
        "{}",
        stderr(&out)
    );
    let out = with_files("arguments", &[("a.imud", low)], &args);
    let lines = "one\n--two\ntr\u{ea}s \u{65e5}\n\n-\n";
    assert_eq!(stdout(&out), lines, "{}", stderr(&out));
    let out = with_files("arguments", &[("a.imud", high)], &["run", "a.imud"]);
    assert_eq!(stdout(&out), "[]\n");
}

#[test]
fn input_asks_and_reads_the_answer() {
    let text = "levelDefine: high\nimport std.io\nname = io.input(\"Name: \")\n\
                println(\"<{name}> <{io.input()}>\")\n\
                try: io.input(\"More? \")\nexcept error: println(error)\n";
    let out = run_with_input("askinput", text, "José\n\n".as_bytes());
    let expected = "Name: <José> <>\nMore? there is no more input\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn files_are_read_and_written_in_pieces() {
    let text = r#"levelDefine: low

import std.io
import std.string

fn void copy(from: string, to: string) throws {
    let source: io.File = io.open(from);
    defer io.close(source);
    let target: io.File = io.create(to);
    defer io.close(target);
    var buffer: [u8; 8] = [0; 8];
    while true {
        unsafe {
            let count: i64 = io.read(source, buffer[..]);
            if count == 0 {
                break;
            }
            io.write(target, buffer[..count]);
        }
    }
}

fn main() {
    try {
        io.write_file("a.txt", "one line and another\n");
        copy("a.txt", "b.txt");
        let more: io.File = io.append("b.txt");
        io.write(more, b"end\n");
        io.close(more);
        print(io.read_file("b.txt"));
        var line: [u8; 16] = [0; 16];
        unsafe {
            var count: i64 = 1;
            while count > 0 {
                count = io.read(io.stdin(), line[..]);
                println(count);
                io.write(io.stdout(), line[..count]);
            }
        }
        io.close(io.stdout());
    } catch problem { println(problem); }
    try { copy("none", "x"); } catch { println("no source"); }
    try { copy("a.txt", "no/x"); } catch { println("no target"); }
    try { let f: io.File = io.open("a.txt"); io.close(f); io.close(f); } catch problem { println(problem); }
    try { io.write(io.stdin(), b"x"); } catch problem { println(problem); }
}
"#;
    let dir = workdir("io_pieces");
    fs::write(dir.join("t.imud"), text).unwrap();
    let input = "hello\nthis is longer than sixteen\nend";
    let out = isimud_with_input(&dir, &["run", "t.imud"], input);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "one line and another\nend\n6\nhello\n16\nthis is longer t12\nhan sixteen\n3\nend0\n\
         this file cannot do that\nno source\nno target\nthe file is closed\n\
         this file cannot do that\n"
    );
}

#[test]
fn an_empty_write_still_needs_an_open_file() {
    let text = "levelDefine: low\nimport std.io\nfn main() {\n    try {\n        let f: io.File = io.create(\"x\");\n        io.close(f);\n        io.write(f, b\"\");\n        println(\"written\");\n    } catch problem { println(problem); }\n}\n";
    let dir = workdir("io_empty_write");
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "the file is closed\n");
}

#[test]
fn std_math_works_at_every_level() {
    let high = "levelDefine: high
import std.math
println(math.sqrt(16), math.PI, math.TAU == 2 * math.PI, math.log(math.E))
println(math.floor(-2.5), math.ceil(-2.5), math.trunc(-2.5), math.round(2.5))
println(math.gcd(12, -18), math.lcm(4, 6), math.factorial(5), math.hypot(3, 4))
println(math.log(8, 2), math.log2(8), math.log10(1000), math.cbrt(27))
println(math.degrees(math.PI), math.radians(180) == math.PI, math.atan2(1, 1) * 4 == math.PI)
println(math.min(2, 1), math.max(1.5, 2.5), math.abs(-3), math.clamp(12, 0, 10))
println(math.is_nan(math.sqrt(-1)), math.is_finite(math.INFINITY), -math.INFINITY)
println(math.sin(0), math.cos(0), math.tan(0), math.exp(0), math.pow(2, 0.5) == math.sqrt(2))
println(math.gcd(0, 0), math.lcm(0, 5))
try: math.factorial(-1)
except error: println(error)
";
    let expected = "4.0 3.141592653589793 true 1.0\n-3 -2 -2 2\n6 12 120 5.0\n3.0 3.0 3.0 3.0\n\
                    180.0 true true\n1 2.5 3 10\ntrue false -inf\n0.0 1.0 0.0 1.0 true\n0 0\n\
                    `factorial` needs a number that is not negative\n";
    let medium = "levelDefine: medium
import std.math
fn main() { println(math.sqrt(2.25)) println(math.floor(2.5) + 1) println(math.max(1, 2)) }
";
    let low = "levelDefine: low
import std.math
import std.math.{sqrt}
fn main() {
    let small: i32 = -3;
    let area: f64 = math.PI * 2.0;
    println(math.abs(small));
    println(sqrt(area * area) == area);
}
";
    let medium = medium.replace(") println", ")\n println");
    for (name, text, expected) in [
        ("math_high", high, expected),
        ("math_medium", &medium, "1.5\n3\n2\n"),
        ("math_low", low, "3\ntrue\n"),
    ] {
        let out = with_files(name, &[("t.imud", text)], &["run", "t.imud"]);
        assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    }
}

#[test]
fn std_math_explains_wrong_names() {
    for (index, (text, message)) in [
        ("println(math.pi)", "write `math.PI`"),
        (
            "println(math.nothing)",
            "module `std.math` has no `nothing`",
        ),
        ("println(math.PI())", "`PI` is a constant, not a function"),
        ("println(math.sqrt)", "function `sqrt` must be called"),
        ("math.PI = 3.0", "what module `math` has cannot change"),
    ]
    .iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\nimport std.math\n{text}\n");
        let test = format!("math_wrong_{index}");
        let out = with_files(&test, &[("t.imud", &text)], &["check", "t.imud"]);
        assert_eq!(out.status.code(), Some(1), "{text}");
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn std_time_works_at_every_level() {
    let high = "import std.time
day = time.utc(1766498709)
println(day, day.year, day.month, day.day, day.hour, day.minute, day.second)
println(day.text(), day.weekday(), day.day_of_year(), day.timestamp() == 1766498709)
println(day.format('%d/%m/%Y %H:%M:%S 100%%'), time.utc(-1).text(), time.utc(-62135596800).text())
println(time.utc(951782400).text(), time.utc(4107542400).text(), time.utc(0.9).text())
christmas = time.date(2026, 12, 25)
println(christmas.timestamp() - day.timestamp())
println(time.parse('2026-12-25') == christmas, time.parse('2024-02-29 23:59:58').text())
far = time.parse('2026-12-25T10:00:00-03:00')
println(far.text(), far.offset, time.utc(far.timestamp()).text(), time.parse('2026-12-25T10:00:00Z').hour)
start = time.monotonic()
before = time.now()
time.sleep(0.05)
passed = time.monotonic() - start
println(passed >= 0.05, passed < 5, time.now() - before > 0.04, before > 1766000000)
time.sleep(0)
time.sleep(-1)
today = time.today()
println(today.timestamp() >= before // 1, today == time.local(today.timestamp()))
for text in ['', '2026-13-01', '2026-02-29', '2026-1-1', '2026-12-25x', '2026-12-25 24:00:00', '2026-12-25T10:00:00+3']:
    try: time.parse(text)
    except error: println(error)
try: time.date(2026, 0, 1)
except error: println(error)
try: day.format('%Q')
except error: println(error)
";
    let expected = "DateTime(year: 2025, month: 12, day: 23, hour: 14, minute: 5, second: 9, offset: 0) \
                    2025 12 23 14 5 9\n\
                    2025-12-23 14:05:09 2 357 true\n\
                    23/12/2025 14:05:09 100% 1969-12-31 23:59:59 0001-01-01 00:00:00\n\
                    2000-02-29 00:00:00 2100-03-01 00:00:00 1970-01-01 00:00:00\n\
                    31658091.0\ntrue 2024-02-29 23:59:58\n\
                    2026-12-25 10:00:00 -10800 2026-12-25 13:00:00 10\n\
                    true true true true\ntrue true\n\
                    `` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    there is no month 13\nmonth 2 of 2026 has no day 29\n\
                    `2026-1-1` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    `2026-12-25x` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    `24:00:00` is not a time of the day\n\
                    `2026-12-25T10:00:00+3` is not a date, as in `2026-12-25` or `2026-12-25 14:30:00`\n\
                    there is no month 0\n\
                    `%Q` has no meaning in a format of dates\n";
    assert_levels(
        "std_time",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.time
fn main() throws {
    let day = time.date(2026, 12, 25, 8)
    println(day.year + 1)
    println(day.text())
    println(time.utc(day.timestamp() + 86400.0).day)
}
",
                "2027\n2026-12-25 08:00:00\n26\n",
            ),
            (
                "low",
                "import std.time
fn main() throws {
    let start: f64 = time.monotonic();
    time.sleep(0.01);
    println(time.monotonic() - start >= 0.01);
    let day: time.DateTime = time.utc(0.0);
    println(day.weekday());
}
",
                "true\n4\n",
            ),
        ],
    );
}

#[test]
fn std_random_works_at_every_level() {
    let high = "import std.random
random.seed(7)
first = [random.between(1, 1000) for i in range(5)]
parts = [random.fraction() for i in range(3)]
random.seed(7)
println(first == [random.between(1, 1000) for i in range(5)], parts == [random.fraction() for i in range(3)])
println(first, parts)
counts = [0, 0, 0, 0, 0, 0]
for i in range(60000): counts[random.between(6, 1) - 1] += 1
println([c > 9500 and c < 10500 for c in counts])
println(random.between(5, 5), random.between(-9223372036854775808, 9223372036854775807) != random.between(-9223372036854775808, 9223372036854775807))
cards = ['a', 'b', 'c', 'd']
mixed = random.shuffled(cards)
println(sorted(mixed), cards, random.choice(cards) in cards, len(random.sample(cards, 2)))
println(random.chance(0), random.chance(1), len(random.token()), len(random.token(4)), random.token() != random.token())
try: random.choice(['a'][1:])
except error: println(error)
try: random.sample(cards, 5)
except error: println(error)
";
    let expected = "true true\n[995, 675, 639, 665, 665] \
                    [0.872773938745132, 0.060752079492816136, 0.1044357892428116]\n[true, true, true, true, true, true]\n5 true\n\
                    [\"a\", \"b\", \"c\", \"d\"] [\"a\", \"b\", \"c\", \"d\"] true 2\n\
                    false true 32 8 true\n\
                    an empty list has nothing to choose\n\
                    a sample of 5 needs more than the 4 values of the list\n";
    assert_levels(
        "std_random",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.random
fn main() throws {
    let dice = random.between(1, 6)
    println(dice >= 1 && dice <= 6)
    println(random.choice([3, 3]))
}
",
                "true\n3\n",
            ),
            (
                "low",
                "import std.random
fn main() throws {
    let part: f64 = random.fraction();
    println(part >= 0.0 && part < 1.0);
}
",
                "true\n",
            ),
        ],
    );
}

#[test]
fn std_path_takes_paths_apart() {
    let high = "import std.path
for text in ['a/b/song.tar.gz', 'song', '/', '/song.mp3', 'a/b/', '.hidden', 'a/.', '', 'a//b', 'x.']:
    println([path.name(text), path.folder(text), path.stem(text), path.extension(text)])
println(path.join('a', 'b'), path.join('a/', 'b'), path.join('', 'b'), path.join('a', ''), path.join('a', '/b'))
println(path.is_absolute('//a/b'), path.is_absolute('a'), path.is_absolute(path.absolute('a')), path.name(path.absolute('a/b')))
";
    let expected = r#"["song.tar.gz", "a/b", "song.tar", "gz"]
["song", "", "song", ""]
["", "/", "", ""]
["song.mp3", "/", "song", "mp3"]
["b", "a", "b", ""]
[".hidden", "", ".hidden", ""]
[".", "a", ".", ""]
["", "", "", ""]
["b", "a", "b", ""]
["x.", "", "x", ""]
a/b a/b b a /b
true false true b
"#;
    assert_levels(
        "std_path",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.path\nfn main() { println(path.extension(\"a/b.txt\")) }\n",
                "txt\n",
            ),
            (
                "low",
                "import std.path\nfn main() { println(path.join(\"a\", \"b.txt\")); }\n",
                "a/b.txt\n",
            ),
        ],
    );
}

#[test]
fn std_io_works_with_folders() {
    let high = "import std.io
import std.time
io.create_folder('music/rock/old')
io.create_folder('music/rock')
io.write_file('music/rock/song.txt', 'la la')
io.write_file('music/list.txt', 'one')
println(io.exists('music'), io.is_folder('music'), io.is_file('music'), io.exists('none'), io.is_file('music/list.txt'))
println(io.file_size('music/rock/song.txt'), time.now() - io.modified('music/list.txt') < 60)
println(io.walk('music'), io.list_folder('music'))
io.copy_file('music/rock/song.txt', 'music/copy.txt')
io.rename('music/copy.txt', 'music/list.txt')
println(io.read_file('music/list.txt'), io.exists('music/copy.txt'))
io.rename('music/rock', 'music/pop')
println(io.walk('music'), len(io.current_folder()) > 0)
for attempt in range(8):
    try:
        if attempt == 0: io.delete_folder('music')
        elif attempt == 1: io.file_size('none')
        elif attempt == 2: io.copy_file('music/list.txt', 'music/../music/list.txt')
        elif attempt == 3: io.create_folder('music/list.txt/deep')
        elif attempt == 4: io.rename('none', 'other')
        elif attempt == 5: io.copy_file('music/pop', 'other')
        elif attempt == 6: io.create_folder('music/list.txt')
        else: io.delete_folder('music/list.txt', true)
        println('no error', attempt)
    except error: println(str(error).split(': ')[0])
println(io.read_file('music/list.txt'))
io.delete_folder('music', true)
println(io.exists('music'))
";
    let expected = "true true false false true\n5 true\n\
                    [\"music/list.txt\", \"music/rock/song.txt\"] [\"list.txt\", \"rock\"]\n\
                    la la false\n[\"music/list.txt\", \"music/pop/song.txt\"] true\n\
                    cannot delete \"music\"\ncannot read \"none\"\n\
                    cannot copy \"music/list.txt\"\ncannot create \"music/list.txt/deep\"\n\
                    cannot rename \"none\"\ncannot copy \"music/pop\"\n\
                    cannot create \"music/list.txt\"\ncannot delete \"music/list.txt\"\n\
                    la la\nfalse\n";
    assert_levels(
        "std_io_folders",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.io
fn main() throws {
    io.create_folder(\"a/b\")
    println(io.is_folder(\"a/b\"))
    io.delete_folder(\"a\", true)
    println(io.exists(\"a\"))
}
",
                "true\nfalse\n",
            ),
            (
                "low",
                "import std.io
fn main() throws {
    io.write_file(\"a.txt\", \"four\");
    let size: i64 = io.file_size(\"a.txt\");
    println(size);
}
",
                "4\n",
            ),
        ],
    );
}

/// Deleting a folder deletes the links in it, and never what they lead to.
#[cfg(unix)]
#[test]
fn deleting_a_folder_leaves_what_its_links_lead_to() {
    let dir = workdir("delete_links");
    fs::create_dir_all(dir.join("kept/inner")).unwrap();
    fs::write(dir.join("kept/inner/file.txt"), "kept").unwrap();
    fs::create_dir_all(dir.join("gone")).unwrap();
    std::os::unix::fs::symlink("../kept", dir.join("gone/link")).unwrap();
    std::os::unix::fs::symlink("nowhere", dir.join("gone/broken")).unwrap();
    std::os::unix::fs::symlink("kept", dir.join("outer")).unwrap();
    let text = "import std.io
println(io.walk('gone'))
io.delete_folder('gone', true)
io.delete_folder('outer', true)
println(io.exists('gone'), io.exists('outer'), io.read_file('kept/inner/file.txt'))
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let expected = "[\"gone/broken\", \"gone/link\"]\nfalse false kept\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn std_env_reads_variables() {
    let dir = workdir("env_get");
    let text = "import std.env
println(env.get('ISIMUD_TEST_A'), env.get('ISIMUD_TEST_B', 'other'), env.has('ISIMUD_TEST_A'), env.has('ISIMUD_TEST_B'))
println('[' + env.get('ISIMUD_TEST_EMPTY', 'other') + ']', env.has('ISIMUD_TEST_EMPTY'))
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .args(["run", "t.imud"])
        .current_dir(&dir)
        .env("ISIMUD_TEST_A", "olá")
        .env("ISIMUD_TEST_EMPTY", "")
        .env_remove("ISIMUD_TEST_B")
        .output()
        .unwrap();
    assert_eq!(
        stdout(&out),
        "olá other true false\n[] true\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn std_process_runs_programs() {
    let dir = workdir("std_process");
    fs::write(dir.join("helper.imud"), HELPER).unwrap();
    let built = isimud(&dir, &["build", "helper.imud", "-o", "helper.exe"]);
    assert!(built.status.success(), "{}", stderr(&built));
    fs::create_dir(dir.join("inside")).unwrap();
    fs::write(dir.join("inside/only.txt"), "").unwrap();
    let text = r#"import std.process
import std.path
helper = path.absolute('helper.exe')
strange = ['', 'a b', '"quoted"', 'back\\', 'a\\"b c\\\\', '$HOME', '%PATH%', '*', 'olá', '&& echo no']
found = process.run(helper, ['args'] + strange)
println(found.output == str(strange) + '\n', found.code, found.ok())
println(process.run(helper, ['echo'], 'hello\n'))
println(process.run(helper, ['fail', '7']))
crash = process.run(helper, ['crash'])
println(crash.code, crash.ok(), crash.errors.starts_with('panic: '), crash.output == '')
println(len(process.run(helper, ['much'], 'x').output))
println(process.run(helper, ['folder'], '', 'inside').output.trim())
try: process.run('no-such-program-here', [])
except error: println(str(error).split(': ')[0])
try: process.run('some.BAT', ['x'])
except error: println(error)
child = process.start(helper, ['args', 'from a child'])
println(child.wait(), child.wait(), child.is_running())
busy = process.start(helper, ['forever'])
println(busy.is_running())
busy.stop()
println(busy.wait() != 0, busy.is_running())
busy.stop()
println(process.id() > 0)
print('the end')
process.exit(3)
"#;
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let script = if cfg!(windows) {
        "scripts of `cmd` do not take arguments safely; start `cmd` with them"
    } else {
        "No such file or directory"
    };
    let expected = format!(
        "true 0 true\n\
        Output(code: 0, output: \"got hello!\\n\", errors: \"\")\n\
        Output(code: 7, output: \"partly\", errors: \"\")\n\
        101 false true true\n3000000\n[\"only.txt\"]\n\
        cannot start \"no-such-program-here\"\n\
        cannot start \"some.BAT\": {script}\n\
        [\"from a child\"]\n0 0 false\ntrue\ntrue false\ntrue\nthe end"
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn std_net_connects_programs() {
    let high = "import std.net
fn answer(client):
    while true:
        try: line = client.read_line()
        except error: break
        client.send('you said ' + line + '\\n')
    client.close()
fn serve(server, count):
    tasks = []
    for i in range(count): tasks.append(async answer(server.accept()))
    for task in tasks: await task
fn talk(port, name):
    connection = net.connect('localhost', port)
    connection.send(name + '\\r\\nsecond ' + name + '\\nrest')
    first = connection.read_line()
    connection.finish()
    return first + '|' + connection.read_all()
server = net.listen(0)
port = server.port()
serving = async serve(server, 5)
tasks = [async talk(port, 'olá ' + str(n)) for n in range(5)]
for task in tasks: println((await task).replace('\\n', '/'))
await serving
println(port > 0, server.address() == '127.0.0.1:' + str(port))
server.close()
try: net.connect('127.0.0.1', port)
except error: println(str(error).split(': ')[0] == 'cannot connect to \"127.0.0.1:' + str(port) + '\"')
";
    let expected = "you said olá 0|you said second olá 0/you said rest/\n\
                    you said olá 1|you said second olá 1/you said rest/\n\
                    you said olá 2|you said second olá 2/you said rest/\n\
                    you said olá 3|you said second olá 3/you said rest/\n\
                    you said olá 4|you said second olá 4/you said rest/\n\
                    true true\ntrue\n";
    assert_levels(
        "std_net",
        [
            ("high", high, expected),
            (
                "medium",
                "import std.net
import std.string
fn void greet(server: net.Server) throws {
    let client = server.accept()
    client.send(\"hi\\n\")
    client.close()
}
fn main() throws {
    let server = net.listen(0)
    let task = async greet(server)
    let connection = net.connect(\"127.0.0.1\", server.port())
    println(connection.read_line())
    await task
    connection.close()
}
",
                "hi\n",
            ),
            (
                "low",
                "import std.net
fn void send(server: net.Server) throws {
    let client: net.Connection = server.accept();
    var bytes: [u8; 4] = [0, 255, 10, 7];
    unsafe { client.write(bytes[..]); }
    client.close();
}
fn main() throws {
    let server: net.Server = net.listen(0);
    let task: Task[void] = async send(server);
    let connection: net.Connection = net.connect(\"127.0.0.1\", server.port());
    var bytes: [u8; 16] = [0; 16];
    var total: i64 = 0;
    while true {
        var count: i64 = 0;
        unsafe { count = connection.read(bytes[total..]); }
        if count == 0 { break; }
        total += count;
    }
    println(\"{total} {bytes[1]} {bytes[3]}\");
    await task;
}
",
                "4 255 7\n",
            ),
        ],
    );
}

#[test]
fn connections_fail_and_end_clearly() {
    let text = "levelDefine: high
import std.net
import std.time
fn wait_for(server): return server.accept()
fn read(connection): return connection.read_line()
fn attempt(what, server, connection):
    if what == 0: net.connect('127.0.0.1', 70000)
    elif what == 1: net.connect('no-such-host.invalid', 80)
    elif what == 2: connection.read_line()
    elif what == 3: connection.send('x')
    elif what == 4: net.listen(server.port())
    else: server.accept()
server = net.listen(0)
connection = net.connect('127.0.0.1', server.port())
other = server.accept()
connection.limit(0.05)
start = time.monotonic()
for what in range(3):
    try: attempt(what, server, connection)
    except error: println(str(error).replace(str(server.port()), 'PORT').split(': ')[0] if what != 2 else error)
println(time.monotonic() - start >= 0.05)
connection.limit(0)
reading = async read(connection)
time.sleep(0.05)
connection.close()
connection.close()
try: await reading
except error: println(error)
try: attempt(3, server, connection)
except error: println(error)
try: attempt(4, server, connection)
except error: println(str(error).replace(str(server.port()), 'PORT').split(': ')[0])
try: println('[' + other.read_all() + ']')
except error: println(error)
waiting = async wait_for(server)
time.sleep(0.05)
server.close()
try: await waiting
except error: println(error)
try: attempt(5, server, connection)
except error: println(error)
";
    let out = with_files("net_fails", &[("t.imud", text)], &["run", "t.imud"]);
    let expected = "a port is a number from 1 to 65535, not 70000\n\
                    cannot connect to \"no-such-host.invalid:80\"\n\
                    nothing arrived in the time that the connection waits\ntrue\n\
                    the connection is closed\nthe connection is closed\n\
                    cannot listen at \"127.0.0.1:PORT\"\n[]\n\
                    the server is closed\nthe server is closed\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

/// Both sides send more than the system keeps, so that each has to wait for the other.
#[test]
fn large_texts_cross_a_connection() {
    let text = "levelDefine: high
import std.net
fn serve(server):
    client = server.accept()
    text = client.read_all()
    client.send(text)
    client.close()
    return len(text)
fn flood(server):
    client = server.accept()
    # Nobody reads all of it. If it does not fit in what the system keeps, this fails when
    # the other side closes.
    try: client.send('x' * 2000000)
    except error: client.close()
    return 'done'
server = net.listen(0)
task = async serve(server)
connection = net.connect('127.0.0.1', server.port())
text = 'água ' * 1000000
connection.send(text)
connection.finish()
println(connection.read_all() == text, await task)
long = async flood(server)
connection = net.connect('127.0.0.1', server.port())
try: println(len(connection.read_line()))
except error: println(error)
connection.close()
println(await long)
";
    let out = with_files("net_large", &[("t.imud", text)], &["run", "t.imud"]);
    let expected = "true 5000000\n\
                    a line has more than 1048576 bytes\ndone\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn a_line_of_the_longest_length_arrives() {
    let text = "levelDefine: high
import std.net
import std.string
fn give(port, extra):
    connection = net.connect('127.0.0.1', port)
    connection.send(string.repeat('x', 1048576 + extra) + '\\n')
    connection.close()
server = net.listen(0)
for extra in range(2):
    sending = async give(server.port(), extra)
    connection = server.accept()
    try: println(len(connection.read_line()))
    except error: println(error)
    connection.close()
    try: await sending
    except error: pass
";
    let out = with_files("longest_line", &[("t.imud", text)], &["run", "t.imud"]);
    assert_eq!(
        stdout(&out),
        "1048576\na line has more than 1048576 bytes\n",
        "{}",
        stderr(&out)
    );
}

/// The system keeps a program that ended until someone asks how it did.
#[test]
#[cfg(target_os = "linux")]
fn programs_that_nobody_waits_for_leave_nothing_behind() {
    let text = "levelDefine: high
import std.process
import std.time
for i in range(5): process.start('true', [])
time.sleep(0.3)
last = process.start('true', [])
last.wait()
found = process.run('sh', ['-c', 'cat /proc/[0-9]*/stat 2>/dev/null | grep -c \") Z ' + str(process.id()) + ' \"'])
println(found.output.trim())
";
    let out = with_files("no_zombies", &[("t.imud", text)], &["run", "t.imud"]);
    // The last one ended after the others were looked at, but `wait` asked for it.
    assert_eq!(stdout(&out), "0\n", "{}", stderr(&out));
}

/// A signal that arrives while a connection is being made does not mean that it is there.
#[test]
#[cfg(target_os = "linux")]
fn signals_do_not_make_a_connection_look_ready() {
    let c = r#"#include <arpa/inet.h>
#include <fcntl.h>
#include <signal.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/time.h>
static void ignore(int number) { (void)number; }
/* The port of a server that has no room for more connections. */
int full_server(void) {
    struct sockaddr_in at = {.sin_family = AF_INET};
    at.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    socklen_t size = sizeof at;
    int server = socket(AF_INET, SOCK_STREAM, 0);
    bind(server, (struct sockaddr *)&at, size);
    listen(server, 0);
    getsockname(server, (struct sockaddr *)&at, &size);
    for (int i = 0; i < 4; i++) {
        int other = socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0);
        connect(other, (struct sockaddr *)&at, size);
    }
    struct sigaction action;
    memset(&action, 0, sizeof action);
    action.sa_handler = ignore;
    sigaction(SIGALRM, &action, NULL);
    struct itimerval often = {{0, 20000}, {0, 20000}};
    setitimer(ITIMER_REAL, &often, NULL);
    return ntohs(at.sin_port);
}
"#;
    let text = "levelDefine: low
import std.net
extern \"C\" from \"full.c\" { fn i32 full_server(); }
fn attempt(port: i64) throws { let made: net.Connection = net.connect(\"127.0.0.1\", port, 0.3); println(made.address()); }
fn main() {
    var port: i64 = 0;
    unsafe { port = full_server() as i64; }
    try { attempt(port); } catch error { println(\"no connection\"); }
}
";
    let out = with_files(
        "signals_connect",
        &[("full.c", c), ("t.imud", text)],
        &["run", "t.imud"],
    );
    assert_eq!(stdout(&out), "no connection\n", "{}", stderr(&out));
}

#[test]
fn std_process_runs_commands_in_the_shell() {
    let dir = workdir("std_process_shell");
    fs::create_dir(dir.join("inside")).unwrap();
    fs::write(dir.join("inside/only.txt"), "").unwrap();
    let text = r#"import std.process
import std.os
println(process.shell('echo one&& echo two').output.replace('\r', ''))
println(process.shell('echo "a b" c').output.trim())
println(process.shell('exit 3'))
# `sort` of Windows can take a short text for UTF-16.
finder = 'findstr' if os.name() == 'windows' else 'grep'
println(process.shell(finder + ' an', 'an apple\npear\nbanana\n').output.replace('\r', ''))
println(process.shell('no-such-command-here').ok(), process.shell('no-such-command-here').errors != '')
println(process.shell('dir /b' if os.name() == 'windows' else 'ls | cat', '', 'inside').output.trim())
try: process.shell('a\0b')
except error: println(str(error).split(': ')[1])
println(process.shell('').code)
"#;
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let quoted = if cfg!(windows) { "\"a b\" c" } else { "a b c" };
    let expected = format!(
        "one\ntwo\n\n{quoted}\nOutput(code: 3, output: \"\", errors: \"\")\nan apple\nbanana\n\nfalse true\n\
         only.txt\nan argument cannot contain a zero byte\n0\n"
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn std_os_linux_knows_programs_and_disks() {
    let dir = workdir("std_os_linux");
    let text = r#"import std.os
import std.os.linux
import std.process
if os.name() != 'linux':
    for ask in [fn(): len(linux.release()), fn(): len(linux.programs()), fn(): len(linux.mounts())]:
        try: println(ask())
        except error: println(error)
    try: linux.send_signal(1)
    except error: println(error)
    process.exit(0)
own = [program for program in linux.programs() if program.id == process.id()][0]
println(own.name != '', own.state, own.memory > 0, own.parent > 0)
root = [mount for mount in linux.mounts() if mount.folder == '/'][0]
println(root.device != '', root.kind != '')
load = linux.load()
println(load.one_minute >= 0.0, load.fifteen_minutes >= 0.0, linux.uptime() > 0.0)
println(linux.setting('kernel.ostype'), linux.is_root() == (os.user() == 'root'))
println(linux.release()['ID'] != '')
for bad in ['../version', 'kernel/ostype', 'no.such']:
    try: linux.setting(bad)
    except error: println(error)
for id in [0, -1, 999999999, 2 ** 40]:
    try: linux.send_signal(id)
    except error: println(error)
try: linux.send_signal(process.id(), 9999)
except error: println(error)
child = process.start('sleep', ['60'])
for program in linux.programs():
    if program.parent == process.id(): linux.send_signal(program.id)
println(child.wait())
"#;
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let expected = if cfg!(target_os = "linux") {
        "true R true true\ntrue true\ntrue true true\nLinux true\ntrue\n\
         `../version` is not the name of a setting\n`kernel/ostype` is not the name of a setting\n\
         cannot read \"/proc/sys/no/such\": No such file or directory\n\
         no program has the number 0\nno program has the number -1\n\
         cannot send signal 15 to program 999999999: No such process\n\
         cannot send signal 15 to program 1099511627776: No such process\n"
            .to_string()
            + "cannot send signal 9999 to program "
    } else {
        "`std.os.linux` only works on Linux\n".repeat(4)
    };
    let printed = stdout(&out);
    assert!(printed.starts_with(&expected), "{printed}{}", stderr(&out));
    if cfg!(target_os = "linux") {
        assert!(printed.ends_with(": Invalid argument\n143\n"), "{printed}");
    }
}

#[test]
fn std_os_windows_uses_the_registry() {
    let dir = workdir("std_os_windows");
    let text = r#"import std.os
import std.os.windows
import std.process
key = 'HKEY_CURRENT_USER\\Software\\IsimudTest' + str(process.id())
if os.name() != 'windows':
    for ask in [fn(): windows.read_text(key, 'x'), fn(): str(windows.read_number(key, 'x')), fn(): str(windows.has_value(key, 'x')), fn(): str(windows.value_names(key)), fn(): str(windows.drives()), fn(): str(windows.is_administrator())]:
        try: println(ask())
        except error: println(error)
    for change in [fn(): windows.write_text(key, 'x', 'y'), fn(): windows.write_number(key, 'x', 1), fn(): windows.delete_value(key, 'x'), fn(): windows.delete_key(key)]:
        try: change()
        except error: println(error)
    process.exit(0)
long = 'x' * 3000
windows.write_text(key, 'name', 'olá')
windows.write_text(key, 'long', long)
windows.write_number(key, 'big', 2 ** 40)
windows.write_number(key, 'small', -1)
windows.write_number(key.replace('HKEY_CURRENT_USER', 'hkcu'), 'n', 4294967295)
println(windows.read_text(key, 'name'), windows.read_text(key, 'long') == long)
println(windows.read_number(key, 'big'), windows.read_number(key, 'small'), windows.read_number(key, 'n'))
println(sorted(windows.value_names(key)), windows.has_value(key, 'name'), windows.has_value(key, 'none'))
windows.write_text(key + '\\inside', '', 'default')
println(windows.key_names(key), windows.read_text(key + '\\inside', ''), windows.has_value(key + '\\none', ''))
for bad in [fn(): windows.delete_key(key), fn(): windows.delete_key('HKCU'), fn(): windows.delete_key('x'), fn(): windows.write_number(key, 'a\0b', 1)]:
    try: bad()
    except error: println(str(error).split('": ')[1])
for bad in ['n', 'none']:
    try: windows.read_text(key, bad)
    except error: println(str(error).split('": ')[1])
try: windows.read_number(key, 'name')
except error: println(str(error).split('": ')[1])
windows.delete_value(key, 'n')
windows.delete_value(key, 'n')
println(windows.has_value(key, 'n'))
windows.delete_key(key + '\\inside')
windows.delete_key(key)
println(windows.has_value(key, 'name'), 'C:/' in windows.drives(), windows.is_administrator() in [true, false])
"#;
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let expected = if cfg!(windows) {
        "olá true\n1099511627776 -1 4294967295\n[\"big\", \"long\", \"n\", \"name\", \"small\"] true false\n\
         [\"inside\"] default false\nthere are other keys inside\nPermission denied\n\
         a key starts with a name such as `HKEY_CURRENT_USER`\nit cannot contain a zero byte\n\
         the value is of another kind\nit does not exist\nthe value is of another kind\nfalse\nfalse true true\n"
            .to_string()
    } else {
        "`std.os.windows` only works on Windows\n".repeat(10)
    };
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn std_os_knows_the_system() {
    let dir = workdir("std_os");
    let text = "import std.os
import std.io
import std.path
println(os.name(), os.architecture())
println(os.version() != '', os.description() != '')
println(os.processors() >= 1, os.memory() > 2 ** 24, 0 < os.free_memory() <= os.memory())
println(os.user() != '', os.computer() != '')
for folder in [os.home_folder(), os.temporary_folder(), os.config_folder(), os.data_folder(), os.cache_folder()]:
    println(path.is_absolute(folder), folder.contains('\\\\'), folder.ends_with('/'))
println(io.is_folder(os.temporary_folder()))
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let expected = format!(
        "{} {}\ntrue true\ntrue true true\ntrue true\n{}true\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        "true false false\n".repeat(5)
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn std_os_finds_the_folders_of_the_user() {
    let dir = workdir("std_os_folders");
    let text = "import std.os
println(os.home_folder(), os.temporary_folder())
println(os.config_folder(), os.data_folder(), os.cache_folder())
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let built = isimud(&dir, &["build", "t.imud", "-o", "t.exe"]);
    assert!(built.status.success(), "{}", stderr(&built));
    let run = |variables: &[(&str, &str)]| {
        let mut command = Command::new(dir.join("t.exe"));
        for name in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"] {
            command.env_remove(name);
        }
        let out = command.envs(variables.iter().copied()).output().unwrap();
        assert!(out.status.success(), "{}", stderr(&out));
        stdout(&out)
    };
    if cfg!(windows) {
        let found = run(&[
            ("USERPROFILE", "C:\\Users\\Ana"),
            ("TMP", "C:\\Temp\\"),
            ("APPDATA", "C:\\Roaming"),
            ("LOCALAPPDATA", "C:\\Local"),
        ]);
        assert_eq!(
            found,
            "C:/Users/Ana C:/Temp\nC:/Roaming C:/Local C:/Local\n"
        );
        return;
    }
    let found = run(&[("HOME", "/home/ana"), ("TMPDIR", "/own/tmp/")]);
    let folders = if cfg!(target_os = "macos") {
        "/home/ana/Library/Application Support /home/ana/Library/Application Support \
         /home/ana/Library/Caches"
    } else {
        "/home/ana/.config /home/ana/.local/share /home/ana/.cache"
    };
    assert_eq!(found, format!("/home/ana /own/tmp\n{folders}\n"));
    if cfg!(target_os = "linux") {
        // A path that is not absolute does not count.
        let found = run(&[
            ("HOME", "/home/ana"),
            ("TMPDIR", ""),
            ("XDG_CONFIG_HOME", "/c"),
            ("XDG_DATA_HOME", "d"),
        ]);
        assert_eq!(
            found,
            "/home/ana /tmp\n/c /home/ana/.local/share /home/ana/.cache\n"
        );
    }
}

#[test]
fn std_os_changes_permissions() {
    let dir = workdir("std_os_permissions");
    let text = "import std.os
import std.io
io.write_file('a.txt', 'text')
println(os.can_read('a.txt'), os.can_write('a.txt'), os.can_run('a.txt'))
os.set_writable('a.txt', false)
println(os.can_read('a.txt'), os.can_write('a.txt') and os.user() != 'root')
os.set_writable('a.txt', true)
println(os.can_write('a.txt'))
try:
    os.set_runnable('a.txt', true)
    println(os.can_run('a.txt'))
    os.set_runnable('a.txt', false)
    println(os.can_run('a.txt'))
except error: println(error)
println(os.can_read('none'), os.can_write('none'), os.can_run('none'))
try: os.set_writable('none', true)
except error: println(error)
println(os.can_run('.'))
io.create_folder('inside')
os.set_writable('inside', false)
os.set_writable('inside', true)
io.write_file('inside/b.txt', 'text')
println(io.exists('inside/b.txt'))
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let runs = if cfg!(windows) {
        "cannot change \"a.txt\": Windows runs what has the ending of a program, such as `.exe`"
    } else {
        "true\nfalse"
    };
    let expected = format!(
        "true true false\ntrue false\ntrue\n{runs}\nfalse false false\n\
         cannot change \"none\": No such file or directory\ntrue\ntrue\n"
    );
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

#[test]
fn std_os_makes_links() {
    let dir = workdir("std_os_links");
    let text = "import std.os
import std.io
io.create_folder('inside/more')
io.write_file('inside/a.txt', 'text')
os.create_link('link', 'inside/a.txt')
os.create_link('inside/up', 'more')
os.create_link('olá', 'gone')
println(io.read_file('link'), io.is_link('link'), io.is_folder('inside/up'), io.exists('olá'))
println(os.link_target('link'), os.link_target('inside/up'), os.link_target('olá'))
try: os.create_link('link', 'other')
except error: println(error)
try: os.link_target('inside/a.txt')
except error: println(error)
try: os.link_target('none')
except error: println(error)
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    if cfg!(windows) && stderr(&out).contains("may not make links") {
        return;
    }
    assert_eq!(
        stdout(&out),
        "text true true false\ninside/a.txt more gone\n\
         cannot create \"link\": File exists\n\
         cannot read \"inside/a.txt\": it is not a link\n\
         cannot read \"none\": No such file or directory\n",
        "{}",
        stderr(&out)
    );
}

#[cfg(unix)]
#[test]
fn std_os_lets_a_program_finish_when_asked_to_stop() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::process::ExitStatusExt;
    use std::process::Stdio;

    let dir = workdir("std_os_stop");
    let text = "import std.os
import std.time
import std.env
os.should_stop()
if env.has('ONLY_WAIT'):
    println('ready')
    os.wait_for_stop()
else:
    println('ready')
    while not os.should_stop(): time.sleep(0.01)
println('saved')
if env.has('STAY'): time.sleep(60)
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let built = isimud(&dir, &["build", "t.imud", "-o", "t"]);
    assert!(built.status.success(), "{}", stderr(&built));
    // What runs the tests in the background can have chosen that they ignore Ctrl+C.
    let start = "import os, signal, sys
signal.signal(getattr(signal, sys.argv[1]), getattr(signal, sys.argv[2]))
os.execv(sys.argv[3], sys.argv[3:])";
    let command = |signal: &str, action: &str| {
        let mut command = Command::new("python3");
        command.args(["-c", start, &format!("SIG{signal}"), action]);
        command.arg(dir.join("t"));
        command
    };
    for (signal, variable) in [("INT", "NONE"), ("TERM", "ONLY_WAIT"), ("HUP", "STAY")] {
        let mut child = command(signal, "SIG_DFL")
            .env(variable, "1")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut next = || lines.next().unwrap().unwrap();
        let id = child.id().to_string();
        let send = || {
            Command::new("kill")
                .args(["-s", signal, &id])
                .status()
                .unwrap()
        };
        assert_eq!(next(), "ready");
        assert!(send().success());
        assert_eq!(next(), "saved");
        if variable == "STAY" {
            // The second time it ends at once.
            assert!(send().success());
            assert_eq!(child.wait().unwrap().signal(), Some(1));
        } else {
            assert!(child.wait().unwrap().success());
        }
    }
    // One that it was started to ignore, as `nohup` does, stays ignored.
    let mut child = command("HUP", "SIG_IGN")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    assert_eq!(lines.next().unwrap().unwrap(), "ready");
    for signal in ["HUP", "HUP", "TERM"] {
        let id = child.id().to_string();
        let sent = Command::new("kill").args(["-s", signal, &id]).status();
        assert!(sent.unwrap().success());
    }
    assert_eq!(lines.next().unwrap().unwrap(), "saved");
    assert!(child.wait().unwrap().success());
}

#[test]
fn std_env_changes_variables() {
    let dir = workdir("env_set");
    fs::write(
        dir.join("helper.imud"),
        "import std.env\nprint(env.get('ISIMUD_NEW', 'none'))\n",
    )
    .unwrap();
    let built = isimud(&dir, &["build", "helper.imud", "-o", "helper.exe"]);
    assert!(built.status.success(), "{}", stderr(&built));
    let text = "import std.env
import std.path
import std.process
helper = path.absolute('helper.exe')
env.set('ISIMUD_NEW', 'olá = 1')
println(env.get('ISIMUD_NEW'), process.run(helper, []).output)
env.set('ISIMUD_NEW', '')
println(env.has('ISIMUD_NEW'), '[' + env.get('ISIMUD_NEW', 'x') + ']')
env.remove('ISIMUD_NEW')
env.remove('ISIMUD_NEW')
println(env.has('ISIMUD_NEW'), process.run(helper, []).output)
for name in ['', 'a=b', 'a\\0b']:
    try: env.set(name, 'x')
    except error: println(error)
try: env.set('ISIMUD_NEW', 'a\\0b')
except error: println(error)
";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    assert_eq!(
        stdout(&out),
        "olá = 1 olá = 1\ntrue []\nfalse none\n\
         cannot change the variable \"\": a name needs text without `=` and zero bytes\n\
         cannot change the variable \"a=b\": a name needs text without `=` and zero bytes\n\
         cannot change the variable \"a\\0b\": a name needs text without `=` and zero bytes\n\
         cannot change the variable \"ISIMUD_NEW\": a value cannot contain a zero byte\n",
        "{}",
        stderr(&out)
    );
}
