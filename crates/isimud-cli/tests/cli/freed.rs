//! Mistakes with memory that the compiler finds, and warnings.

use super::*;

const START: &str = "levelDefine: low\nimport std.memory\nstruct Node { value: i32, next: *Node }\n\
                     fn void show(p: *i32) { unsafe { println(p[0]) } }\n\
                     fn void fail(n: i32) throws { if n > 0 { throw \"no\" } }\n";

/// Has a warning in its fifth line, but does nothing wrong when it runs, as the sanitizers would see.
const HARMLESS: &str = "let p: *i32 = memory.alloc::<i32>(4)\nlet early: bool = false\nunsafe {\n\
                        if early { memory.free(p) }\nprintln(p[0])\nmemory.free(p)\n}\n";

/// What `isimud check` says about these functions, which begin in line 6.
fn check(test: &str, code: &str, options: &[&str]) -> Output {
    let dir = workdir(test);
    fs::write(dir.join("t.imud"), format!("{START}{code}")).unwrap();
    let mut args = vec!["check", "t.imud"];
    args.extend(options);
    isimud(&dir, &args)
}

/// The first line of each problem, with its place.
fn problems(out: &Output) -> Vec<String> {
    let text = stderr(out);
    let lines: Vec<_> = text.lines().collect();
    let titles = lines
        .windows(2)
        .filter(|pair| pair[1].contains("--> t.imud:"));
    titles
        .map(|pair| {
            let line = pair[1].split(':').nth(1).unwrap();
            format!("{line}: {}", pair[0])
        })
        .collect()
}

fn assert_refused(test: &str, code: &str, expected: &[&str]) {
    let out = check(test, code, &[]);
    assert_eq!(problems(&out), expected, "{}", stderr(&out));
    assert_eq!(out.status.code(), Some(1));
}

fn assert_warned(test: &str, code: &str, expected: &[&str]) {
    let out = check(test, code, &[]);
    assert_eq!(problems(&out), expected, "{}", stderr(&out));
    assert!(out.status.success());
}

fn assert_fine(test: &str, code: &str) {
    let out = check(test, code, &["--strict"]);
    assert_eq!(stderr(&out), "");
    assert!(out.status.success());
}

#[test]
fn using_memory_that_every_path_freed_is_an_error() {
    let out = check(
        "freed_use",
        "fn main() {\nlet p: *i32 = memory.alloc::<i32>(4)\nunsafe {\nmemory.free(p)\nprintln(p[0])\n}\n}\n",
        &[],
    );
    assert_eq!(
        stderr(&out),
        "error: `p` is used after its memory was freed\n  --> t.imud:10:9\n   |\n10 | println(p[0])\n   |         ^^^^\n   \
         = help: it was freed in line 9\n"
    );
    assert_refused(
        "freed_uses",
        "fn void store(p: *i32) {\nunsafe {\nmemory.free(p)\np[0] = 1\n}\n}\n\
         fn i32 field(n: *Node) {\nunsafe {\nmemory.free(n)\nreturn n.value\n}\n}\n\
         fn void both(p: *i32, c: bool) {\nunsafe {\nif c { memory.free(p) } else { memory.free(p) }\n*p = 1\n}\n}\n\
         fn void copied(p: *i32) {\nlet q: *i32 = p\nunsafe {\nmemory.free(p)\nprintln(q[1])\n}\n}\n\
         fn void moved(p: *i32) {\nunsafe {\nlet q: *i32 = memory.resize(p, 9)\nprintln(p[0])\nprintln(q[0])\nmemory.free(q)\n}\n}\n\
         fn void seen(p: *i32) {\nunsafe {\nlet v: []i32 = p[0..2]\nmemory.free(p)\nprintln(v[0])\n}\n}\n\
         fn main() {}\n",
        &[
            "9: error: `p` is used after its memory was freed",
            "15: error: `n` is used after its memory was freed",
            "21: error: `p` is used after its memory was freed",
            "28: error: `q` is used after its memory was freed",
            "34: error: `p` is used after its memory was freed",
            "43: error: `v` is used after its memory was freed",
        ],
    );
}

#[test]
fn freeing_twice_is_an_error() {
    assert_refused(
        "freed_twice",
        "fn void a(p: *i32) {\nunsafe {\nmemory.free(p)\nmemory.free(p)\n}\n}\n\
         fn void b(p: *i32) {\ndefer unsafe { memory.free(p) }\nunsafe { memory.free(p) }\n}\n\
         fn main() {}\n",
        &[
            "9: error: the memory of `p` is freed twice",
            "13: error: the memory of `p` is freed twice",
        ],
    );
}

#[test]
fn an_address_of_a_variable_that_is_gone_cannot_be_returned() {
    assert_refused(
        "freed_address",
        "struct Pair { a: i32, b: i32 }\n\
         fn *i32 a() {\nvar x: i32 = 7\nreturn &x\n}\n\
         fn *i32 b() {\nvar x: Pair = Pair(a: 1, b: 2)\nlet p: *i32 = &x.b\nreturn p\n}\n\
         fn []i32 c() {\nvar x: [i32; 4] = [1, 2, 3, 4]\nunsafe { return x[..] }\n}\n\
         fn *i32 fine(p: *Pair) { unsafe { return &p.b } }\n\
         fn main() {}\n",
        &[
            "9: error: `x` is gone when the function returns, so its address leads nowhere",
            "14: error: `x` is gone when the function returns, so its address leads nowhere",
            "18: error: `x` is gone when the function returns, so its address leads nowhere",
        ],
    );
}

#[test]
fn what_only_some_paths_do_is_a_warning() {
    assert_warned(
        "freed_maybe",
        "fn void a(p: *i32, c: bool) {\nunsafe {\nif c { memory.free(p) }\nprintln(p[0])\n}\n}\n\
         fn void b(p: *i32, c: bool) {\nunsafe {\nif c { memory.free(p) }\nmemory.free(p)\n}\n}\n\
         fn void c(p: *i32) {\nunsafe {\nfor i in 0..3 { memory.free(p) }\n}\n}\n\
         fn void d(p: *i32) {\nunsafe {\nmemory.free(p)\nshow(p)\n}\n}\n\
         fn void e(p: *i32) {\nunsafe {\ntry {\nfail(1)\nmemory.free(p)\nfail(2)\n} catch error {\np[0] = 1\n}\n}\n}\n\
         fn main() {}\n",
        &[
            "9: warning: `p` may be used after its memory was freed",
            "15: warning: the memory of `p` may be freed twice",
            "20: warning: the memory of `p` may be freed twice",
            "26: warning: `p` may be used after its memory was freed",
            "36: warning: `p` may be used after its memory was freed",
        ],
    );
}

#[test]
fn memory_that_nothing_frees_is_a_warning() {
    assert_warned(
        "freed_never",
        "fn main() {\nlet p: *i32 = memory.alloc::<i32>(4)\nlet q: *i32 = p\nunsafe { q[0] = 1 }\n\
         println(p == null)\n}\n",
        &["7: warning: nothing frees the memory of `p`"],
    );
}

#[test]
fn usual_programs_have_no_warnings() {
    assert_fine(
        "freed_fine",
        "struct Box { items: *i32 }\n\
         fn void free_all(first: *Node) {\nvar node: *Node = first\nwhile node != null {\nunsafe {\n\
         let next: *Node = node.next\nmemory.free(node)\nnode = next\n}\n}\n}\n\
         fn i32 early(n: i32) {\nlet p: *i32 = memory.alloc::<i32>(1)\ndefer unsafe { memory.free(p) }\n\
         if n > 1 { return 1 }\nfor i in 0..3 { if i == 1 { continue }\nunsafe { p[0] += 1 } }\n\
         unsafe { return p[0] }\n}\n\
         fn void grow() {\nvar p: *i32 = null\ndefer unsafe { memory.free(p) }\nfor i in 1..9 {\n\
         unsafe {\np = memory.resize(p, i as i64)\np[0] = 1\n}\n}\n}\n\
         fn void again(p: *i32) {\nvar q: *i32 = p\nunsafe {\nmemory.free(q)\nq = null\nmemory.free(q)\n\
         q = memory.alloc::<i32>(1)\nq[0] = 1\nmemory.free(q)\n}\n}\n\
         fn void swapped(a: *i32, b: *i32) {\nvar x: *i32 = a\nvar y: *i32 = b\nunsafe {\nmemory.free(x)\n\
         x = y\nx[0] = 1\n}\n}\n\
         fn void reached(p: *i32, c: bool) {\nunsafe {\nif c {\nmemory.free(p)\nreturn\n}\np[0] = 1\n}\n}\n\
         fn void guarded(p: *i32) throws {\nunsafe {\ntry { fail(1) } finally { memory.free(p) }\n}\n}\n\
         fn *i32 given() {\nlet p: *i32 = memory.alloc::<i32>(1)\nreturn p\n}\n\
         fn Box kept() {\nlet p: *i32 = memory.alloc::<i32>(1)\nreturn Box(items: p)\n}\n\
         fn void changed(p: **i32) { unsafe { *p = null } }\n\
         fn void exposed() {\nvar p: *i32 = memory.alloc::<i32>(1)\nunsafe {\nmemory.free(p)\nchanged(&p)\n\
         memory.free(p)\n}\n}\n\
         fn void older() {\nvar old: *i32 = null\nfor i in 0..3 {\nlet p: *i32 = memory.alloc::<i32>(1)\n\
         unsafe {\nmemory.free(old)\np[0] = 1\n}\nold = p\n}\nunsafe { memory.free(old) }\n}\n\
         fn main() {}\n",
    );
}

#[test]
fn warnings_are_shown_and_the_program_runs() {
    let dir = workdir("freed_run");
    fs::write(
        dir.join("t.imud"),
        format!("{START}fn main() {{\n{HARMLESS}}}\n"),
    )
    .unwrap();
    let shown = "warning: `p` may be used after its memory was freed\n  --> t.imud:11:";
    for args in [&["run", "t.imud"][..], &["build", "t.imud"]] {
        let out = isimud(&dir, args);
        assert!(out.status.success(), "{}", stderr(&out));
        assert!(stderr(&out).starts_with(shown), "{}", stderr(&out));
    }
    for args in [
        &["check", "--strict", "t.imud"][..],
        &["run", "--strict", "t.imud"],
        &["build", "--strict", "t.imud", "-o", "strict"],
    ] {
        let out = isimud(&dir, args);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(stdout(&out), "");
        assert_eq!(stderr(&out).matches(shown).count(), 1, "{}", stderr(&out));
    }
    assert!(!dir.join("strict").exists());

    let out = isimud(&dir, &["check", "--json", "t.imud"]);
    assert!(out.status.success());
    assert!(
        stdout(&out).contains("\"severity\":\"warning\""),
        "{}",
        stdout(&out)
    );

    let spoken = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .env("ISIMUD_LANGUAGE", "pt")
        .current_dir(&dir)
        .args(["check", "t.imud"])
        .output()
        .unwrap();
    assert!(
        stderr(&spoken)
            .starts_with("aviso: `p` pode ser usado depois que sua memória foi liberada")
    );
}

#[test]
fn tests_have_warnings_too() {
    let dir = workdir("freed_tests");
    fs::write(
        dir.join("t.imud"),
        format!("{START}fn void test_it() {{\n{HARMLESS}}}\n"),
    )
    .unwrap();
    let out = isimud(&dir, &["test", "t.imud"]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains("warning: `p` may be used after its memory was freed"));
    assert_eq!(
        isimud(&dir, &["test", "--strict", "t.imud"]).status.code(),
        Some(1)
    );
}

#[test]
fn many_defers_inside_each_other_take_no_time() {
    let mut code = String::from("fn void deep(p: *i32) {\n");
    for _ in 0..40 {
        code += "defer { defer { defer { unsafe { p[0] = 1 } } } }\n";
    }
    code += "unsafe { p[0] = 2 }\n}\nfn main() {}\n";
    assert_fine("freed_deep", &code);
    let nested = "defer { ".repeat(25) + "unsafe { p[0] = 1 }" + &" }".repeat(25);
    assert_fine(
        "freed_nested",
        &format!("fn void deep(p: *i32) {{\n{nested}\n}}\nfn main() {{}}\n"),
    );
}
