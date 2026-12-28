use std::fs;
use std::path::{Path, PathBuf};

use isimud_format::format;

/// Checks what a text becomes, and that it then stays as it is.
#[track_caller]
fn becomes(text: &str, expected: &str) {
    let formatted = format(text).expect("it says the same");
    assert_eq!(formatted, expected, "from:\n{text}");
    assert_eq!(format(&formatted).as_deref(), Some(expected), "twice");
}

#[track_caller]
fn stays(text: &str) {
    becomes(text, text);
}

#[test]
fn owners_and_loans_are_apart_from_what_they_lead_to() {
    stays(
        "levelDefine: low\n\nfn own *T f(a: ref var *T, b: ref []own *T, c: own []i32) {\n    \
         let d: own []i32 = c;\n    let e: i32 = own * ref;\n}\n",
    );
    becomes(
        "levelDefine: low\nimport language.portuguese\nfn f(a:dono  *T,b:ref  []T) {}\n",
        "levelDefine: low\nimport language.portuguese\nfn f(a: dono *T, b: ref []T) {}\n",
    );
}

#[test]
fn high_level_blocks_have_four_spaces() {
    becomes(
        "fn area(w,h):\n  if w<0 :\n     return   0\n  return w*h\nprintln(area( 2,3 ))",
        "fn area(w, h):\n    if w < 0:\n        return 0\n    return w * h\nprintln(area(2, 3))\n",
    );
    becomes(
        "if a:\n\tb()\n\tif c:\n\t\td()\n",
        "if a:\n    b()\n    if c:\n        d()\n",
    );
}

#[test]
fn braces_set_the_indentation_below() {
    becomes(
        "levelDefine: medium\nfn int f(a:int){\nif a>1{\nreturn a\n}else{ return 0 }\n}\nfn g(){ }\n",
        "levelDefine: medium\nfn int f(a: int) {\n    if a > 1 {\n        return a\n    } else { return 0 }\n}\nfn g() {}\n",
    );
}

#[test]
fn blank_lines_are_kept_but_not_many() {
    becomes("\n\na = 1\n\n\n\nb = 2  \n\n\n", "a = 1\n\nb = 2\n");
    becomes(
        "levelDefine: low\n\n\nfn f() {\n\n    g();\n\n}\n",
        "levelDefine: low\n\nfn f() {\n    g();\n}\n",
    );
    becomes("", "");
}

#[test]
fn what_is_in_brackets_follows_the_line_that_opens_them() {
    becomes(
        "x = f(\n1,\n   [\n 2,\n],\n   3)\ny = g(h(\n1\n))\n",
        "x = f(\n    1,\n    [\n        2,\n    ],\n    3)\ny = g(h(\n    1\n))\n",
    );
    becomes(
        "levelDefine: medium\nfn f(\na: int,\nb: int\n) {\nreturn\n}\n",
        "levelDefine: medium\nfn f(\n    a: int,\n    b: int\n) {\n    return\n}\n",
    );
}

#[test]
fn lists_made_with_for_can_have_several_lines() {
    becomes(
        "a = [b\nfor b in c\n  if b]\nd = (1\n\nif a else 2)\n",
        "a = [b\n    for b in c\n    if b]\nd = (1\n\n    if a else 2)\n",
    );
}

#[test]
fn a_line_that_goes_on_is_indented() {
    becomes(
        "levelDefine: medium\nfn f() {\nlet a = 1 +\n2 +\n3\nif a > 1 &&\na < 5 {\ng()\n}\nlet b = 1,\nc = 2\n}\n",
        "levelDefine: medium\nfn f() {\n    let a = 1 +\n        2 +\n        3\n    if a > 1 &&\n        a < 5 {\n        g()\n    }\n    let b = 1,\n        c = 2\n}\n",
    );
}

#[test]
fn operators_have_spaces_only_with_two_sides() {
    becomes(
        "a=-1-b* -c**2//3\nd+=not  e\nf = a if b!=c else  - d\ni++\n",
        "a = -1 - b * -c ** 2 // 3\nd += not e\nf = a if b != c else -d\ni++\n",
    );
    becomes(
        "levelDefine: low\nfn *Node f(p:*i32,q : []*u8,r:[u8;4]) throws{\n* p=*q[0]+(&x as *u8)*2;\nlet n:u8=!a&&b&3|~c<<2>>1;\n}\n",
        "levelDefine: low\nfn *Node f(p: *i32, q: []*u8, r: [u8; 4]) throws {\n    *p = *q[0] + (&x as *u8) * 2;\n    let n: u8 = !a && b & 3 | ~c << 2 >> 1;\n}\n",
    );
    becomes(
        "levelDefine: low\nfn f() { let p: *T = memory.alloc :: < *T > ( 2 ); }\n",
        "levelDefine: low\nfn f() { let p: *T = memory.alloc::<*T>(2); }\n",
    );
}

#[test]
fn the_types_of_a_call_are_tight_however_they_were_written() {
    for text in ["\"1\".parse: :<f64>()", "\"1\".parse : : < f64 > ()"] {
        becomes(
            &format!("levelDefine: low\n\nfn main() {{\n    println({text});\n}}\n"),
            "levelDefine: low\n\nfn main() {\n    println(\"1\".parse::<f64>());\n}\n",
        );
    }
}

#[test]
fn a_counting_loop_has_a_block() {
    becomes(
        "levelDefine: low\nfn f() {\nfor i:i64=0;i<9;i++{g(i);}\nfor ;; { i --; }\n}\n",
        "levelDefine: low\nfn f() {\n    for i: i64 = 0; i < 9; i++ { g(i); }\n    for ;; { i--; }\n}\n",
    );
}

#[test]
fn ranges_and_slices_keep_their_look() {
    stays("a[1:2]\nb[::-1]\nc[1 .. n - 1]\nfor i in 0..10: pass\n");
    stays("fn largest[T: Ordered + Shown](a: T): return a\n");
}

#[test]
fn maps_are_tight_and_blocks_are_not() {
    becomes(
        "m = { 'a' :1,'b': 2 }\nn = {}\nprintln({x: 1})\n",
        "m = {'a': 1, 'b': 2}\nn = {}\nprintln({x: 1})\n",
    );
    becomes(
        "levelDefine: medium\nimport a.{ b,c }\nfn f() {let m = { 1:2 };for x in m {g()}}\n",
        "levelDefine: medium\nimport a.{b, c}\nfn f() { let m = {1: 2}; for x in m { g() } }\n",
    );
}

#[test]
fn strings_stay_as_they_are() {
    stays("println('a  ,b{ x+1 }  c', \"{f( 'x' )}{y}\")\n");
    stays("levelDefine: low\nfn f() { g(b\"a  b\"); }\n");
}

#[test]
fn comments_go_with_the_code_they_are_about() {
    becomes(
        "# first  \n\nif a:\n  # inside\n  b()   # why\n  # still inside\n# outside\nc()\nif d:\n  e()\n  # last\n",
        "# first\n\nif a:\n    # inside\n    b()   # why\n    # still inside\n# outside\nc()\nif d:\n    e()\n    # last\n",
    );
    becomes(
        "levelDefine: low\nfn f(/* all */) {// here\n// a\n  g(1,/* b */2); /* c */\n/* d\n   e */\n// f\n}\n",
        "levelDefine: low\nfn f(/* all */) { // here\n    // a\n    g(1, /* b */ 2); /* c */\n    /* d\n   e */\n    // f\n}\n",
    );
    becomes(
        "items = [\n1, # one\n# more\n2]\n",
        "items = [\n    1, # one\n    # more\n    2]\n",
    );
}

#[test]
fn the_cases_of_a_switch_have_their_own_indentation() {
    becomes(
        "levelDefine: medium\nfn f(x: int) {\nswitch x {\ncase 1:\ng()\nh()\n// two\ncase -2: g()\ndefault:\nh()\n}\nmatch y {\nRed => g(),\nBlue => {\nh()\n}\n}\n}\n",
        "levelDefine: medium\nfn f(x: int) {\n    switch x {\n        case 1:\n            g()\n            h()\n        // two\n        case -2: g()\n        default:\n            h()\n    }\n    match y {\n        Red => g(),\n        Blue => {\n            h()\n        }\n    }\n}\n",
    );
}

#[test]
fn the_first_line_and_line_endings_stay() {
    becomes(
        "// about\nlevelDefine: medium; fn f(){}\r\nfn g(){}\r\n",
        "// about\nlevelDefine: medium; fn f() {}\nfn g() {}\n",
    );
    becomes("a=1\r\n\r\nb=2\r\n", "a = 1\r\n\r\nb = 2\r\n");
    becomes("\u{feff}a=1\n", "\u{feff}a = 1\n");
}

#[test]
fn a_file_with_errors_is_not_changed() {
    assert_eq!(format("a = 'open\n"), None);
}

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "isimud")
        {
            found.push(path);
        }
    }
}

/// The library and the examples show the style.
#[test]
fn the_files_of_the_repository_are_formatted() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    sources(&root.join("examples"), &mut found);
    sources(&root.join("library"), &mut found);
    sources(&root.join("benchmarks"), &mut found);
    // Its functions are declared in a way of their own, which only the compiler reads.
    found.retain(|path| !path.ends_with("std/memory.imud"));
    assert!(found.len() > 30, "{found:?}");
    let mut wrong = Vec::new();
    for path in found {
        let text = fs::read_to_string(&path).unwrap();
        let once = format(&text);
        assert!(once.is_some(), "{}", path.display());
        assert_eq!(once.as_deref().and_then(format), once, "{}", path.display());
        if once.as_ref() != Some(&text) {
            wrong.push(path);
        }
    }
    assert!(wrong.is_empty(), "run `isimud fmt` on {wrong:#?}");
}

/// Below the high level, braces say all that there is to know about the indentation.
#[test]
fn indentation_that_was_lost_comes_back() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    sources(&root.join("examples"), &mut found);
    sources(&root.join("library/std"), &mut found);
    let mut count = 0;
    for path in found {
        // Git writes them with CRLF on some systems.
        let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let is_high = !text.contains("levelDefine: low") && !text.contains("levelDefine: medium");
        if is_high || path.ends_with("std/memory.imud") {
            continue;
        }
        let lines: Vec<_> = text.lines().map(str::trim_start).collect();
        let formatted = format(&lines.join("\n"));
        assert_eq!(formatted.as_ref(), Some(&text), "{}", path.display());
        count += 1;
    }
    assert!(count > 10);
}
