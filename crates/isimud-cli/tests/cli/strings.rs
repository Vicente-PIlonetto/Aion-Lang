//! Text, and that it is freed.

use super::*;

#[test]
fn strings_may_contain_nul_and_be_empty() {
    assert_eq!(
        output_of("nul_bytes", "println(\"a\\0b\")\nprintln(\"\")"),
        "a\0b\n\n"
    );
}

#[test]
fn strings_can_be_built_at_run_time() {
    let body = r#"let name = "Ana"
    var s = "Olá, " + name + "!"
    println(s); println("{name} tem {20 + 1} anos, {1.5}m, {true}, {u8(7)}, {-3}")
    println("{"<{name}>"}{name == "A" + "na"}{name != "Ana"}{"" == ""}{"a" == "a\0"}")
    let before = s
    s += s; s += "{s == before}"
    println(s); println(before)
    println("\{{string(-0.5) + string(18446744073709551615 / u64(1))}}")"#;
    assert_eq!(
        output_of("strings", body),
        "Olá, Ana!\nAna tem 21 anos, 1.5m, true, 7, -3\n<Ana>truefalsetruefalse\n\
         Olá, Ana!Olá, Ana!false\nOlá, Ana!\n{-0.518446744073709551615}\n"
    );
}

#[test]
fn every_string_is_freed_exactly_once() {
    let text = r#"fn main() {
        var s = ""
        for i in 0..1000 {
            let part = "{i}," + ""
            if i % 3 == 0 { continue }
            if i == 900 { break }
            s += part
        }
        s = s
        s += s
        "unused {s}"
        pick(true, "a{1}", s)
        println(pick(false, s, "b" + pick(true, "c{2}", s)))
        println(early("x{1}") + early(""))
        if s == "{s}" && s == s + "" { println(repeat("ab", 3)) }
        let last = s
        s = "literal"
        println(s)
    }
    fn string pick(first: bool, a: string, b: string) {
        if first { return a }
        let copy = b
        return copy
    }
    fn int early(s: string) {
        let t = s + "!"
        while true {
            let u = t + t
            if u == "!!" { return 1 }
            return 2
        }
        return 0
    }
    fn string repeat(s: string, times: int) {
        if times == 0 { return "" }
        return s + repeat(s, times - 1)
    }"#;
    assert_eq!(
        output_without_leaks("leaks", text),
        "bc2\n3\nababab\nliteral\n"
    );
}

#[test]
fn strings_in_structs_are_freed_exactly_once() {
    let text = r#"struct Inner { text: string, n: int }
    struct Outer { inner: Inner, label: string, plain: Plain }
    struct Plain { n: int }
    fn main() {
        var o = make(1)
        o.inner.text += "{o.inner.n}"
        o.inner.text += o.inner.text
        o.label = o.inner.text
        o.inner = make(2).inner
        o.inner = o.inner
        for i in 0..4 {
            let copy = o
            if i == 1 { continue }
            o = make(i)
            o.inner.text = copy.label + make(i).label
            if i == 2 { break }
        }
        make(3)
        make(4).inner
        make(5).inner.text
        println(o.inner.text)
        println(make(6).inner.text == make(6).inner.text)
        println(make(7).plain.n + early(o, make(8).inner))
        if false { let unused = make(9) }
    }
    fn Outer make(n: int) {
        let inner = Inner(text: "t{n}", n: n)
        return Outer(label: "l{n}", inner: inner, plain: Plain(n: n))
    }
    fn int early(o: Outer, i: Inner) {
        let copy = Outer(inner: i, label: o.label, plain: o.plain)
        if copy.inner.n == 8 { return copy.inner.n }
        let later = copy
        return 0
    }"#;
    assert_eq!(
        output_without_leaks("struct_leaks", text),
        "l0l2\ntrue\n15\n"
    );
}

#[test]
fn appending_in_a_loop_takes_linear_time() {
    let body = "var s = \"\"
    for i in 0..3000000 { s += \"x\" }
    println(s == s + \"\")";
    let start = std::time::Instant::now();
    assert_eq!(output_of("append", body), "true\n");
    // Copying the whole string each time would take minutes.
    assert!(start.elapsed().as_secs() < 20);
}

#[test]
fn print_leaves_the_line_open_and_println_ends_it() {
    let text = "levelDefine: high\nprint(\"a\")\nprint(1)\nprint(u8(2))\nprint(1.5)\nprint(true)\n\
                print([1, 2])\nprintln()\nprintln(\"b\")\nprintln([1])\nprint(\"c\\n\")\nprint(\"end\")\n";
    let out = with_files("println", &[("a.imud", text)], &["run", "a.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "a121.5true[1, 2]\nb\n[1]\nc\nend");
}

#[test]
fn printing_builds_no_string_and_waits_for_every_part() {
    let text = "levelDefine: low\nfn main() {\n    println(\"a{1} {2 as u8} {true} {1.5}!\")\n    \
                try { println(\"never {1} {f()}\") } catch error { println(\"b {error}\") }\n}\n\
                fn i32 f() throws { throw \"failed\" }\n";
    let out = with_files("printparts", &[("a.imud", text)], &["run", "a.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "a1 2 true 1.5!\nb failed\n");
    let dir = workdir_of("printparts");
    let ir = stdout(&isimud(&dir, &["build", "a.imud", "--emit-llvm"]));
    let calls: Vec<_> = ir.lines().filter(|line| line.contains("call")).collect();
    assert!(
        !calls
            .iter()
            // The text of an error is not a new one.
            .filter(|line| !line.contains("string_from_error"))
            .any(|line| line.contains("string_append") || line.contains("string_from")),
        "{calls:?}"
    );
}

#[test]
fn a_file_without_the_string_library_is_told_so() {
    let text =
        "levelDefine: low\nfn main() {\n    let a: string = \"a\";\n    println(a + \"b\");\n}\n";
    assert_eq!(
        errors_with_files("nostrings", &[("a.imud", text)], "a.imud"),
        "error: strings need `import std.string` at this level\n --> a.imud:3:12\n  |\n\
         3 |     let a: string = \"a\";\n  |            ^^^^^^\n  \
         = help: without it, text can only be printed, thrown or passed on\n"
    );
}

#[test]
fn every_alphabet_has_its_letters_in_both_cases() {
    let text = "levelDefine: high\nimport std.string\n\
                println(string.upper(\"șț ϐѡ ếạ ქ µ ԱՖ ա 𐐨 ı\"))\nprintln(string.lower(\"ȘȚ ѠΘ ẾẠ ԱՖ 𐐀 İ\"))\n";
    let out = with_files("letters", &[("a.imud", text)], &["run", "a.imud"]);
    assert_eq!(stdout(&out), "ȘȚ ΒѠ ẾẠ Ქ Μ ԱՖ Ա 𐐀 ı\nșț ѡθ ếạ աֆ 𐐨 İ\n");
}

#[test]
fn a_string_with_too_many_references_is_never_freed() {
    // A program would take billions of steps to get there.
    let check = r#"
#include "isimud_rt.c"
#include <assert.h>
int main(void) {
    IsimudString *text = new_string("text", 4, 4);
    assert(text->references == 1 && room_of(text) >= 4);
    isimud_rt_string_retain(text);
    isimud_rt_string_release(text);
    assert(text->references == 1);
    text->references = INT32_MAX;
    isimud_rt_string_retain(text);
    assert(text->references < 0);
    isimud_rt_string_retain(text);
    isimud_rt_string_release(text);
    isimud_rt_string_release(text);
    assert(text->references < 0 && memcmp(text->bytes, "text", 4) == 0);

    IsimudString *long_text = new_string("", 0, 0);
    for (int64_t size = 1; size < 100; size++) {
        long_text = isimud_rt_string_append(long_text, new_string("x", 1, 1));
        assert(long_text->length == size && room_of(long_text) >= size);
    }
    isimud_rt_string_release(long_text);
    return 0;
}
"#;
    let dir = workdir("strings_references");
    fs::write(dir.join("check.c"), check).unwrap();
    let clang = std::env::var_os("ISIMUD_CLANG").unwrap_or_else(|| "clang".into());
    let mut command = Command::new(clang);
    command
        .arg(dir.join("check.c"))
        .arg("-I")
        .arg(repo_root().join("library/runtime"))
        .arg("-o")
        .arg(dir.join("check"));
    let libraries = match std::env::consts::OS {
        "windows" => "",
        "macos" => "-lm -framework Security -framework CoreFoundation",
        _ => "-lm -ldl",
    };
    let built = command.args(libraries.split_whitespace()).output().unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let out = Command::new(dir.join("check")).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
}
