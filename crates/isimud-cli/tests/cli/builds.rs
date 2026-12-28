//! How programs are built: in units, for size and with a profile.

use super::*;

/// Has something of everything that units share.
const MAIN: &str = r#"levelDefine: high
import shapes
import counts

class Local:
    name: string

fn describe(value: any) -> string:
    match value:
        list[int] as items: return "list of {len(items)}"
        shapes.Point as p: return "point {p.x}"
        else: return "other"

fn slow(n: int) -> int: return n * 2

println(shapes.names([shapes.Point(x: 1, y: 2), shapes.Point(x: 3, y: 4)]))
println(describe(shapes.anything()))
println(describe(shapes.some_point()))
println(describe([1, 2, 3]))
println(shapes.Point(x: 1, y: 2) == shapes.some_point())
counts.add(5)
name = Local(name: "é \"@.str.0 %struct.1\"")
println("{counts.sum()} {counts.LIMIT} {counts.of("b")} {name.name}")
task = async slow(21)
println(await task)
numbers = [1, 2]
try:
    println(shapes.at(numbers, 7))
except shapes.Missing as error:
    println("caught {error.message}")
"#;

const SHAPES: &str = r#"levelDefine: high
public struct Point:
    public x: int
    public y: int
public struct Missing:
    public message: string
public fn names(points: list[Point]) -> string: return "{points}"
public fn anything() -> any: return [1, 2]
public fn some_point() -> any: return Point(x: 9, y: 9)
public fn at(items: list[int], index: int) -> int:
    if index >= len(items): raise Missing(message: "no {index}")
    return items[index]
"#;

const COUNTS: &str = r#"levelDefine: medium
import std.string
var total = 0
let table = {"a": 1, "b": 2}
public fn int sum() { return total }
public fn int of(name: string) { return table[name] }
public const LIMIT = 10
public fn add(n: int) { total += n }
"#;

fn project(test: &str) -> PathBuf {
    let dir = workdir(test);
    fs::write(dir.join("main.imud"), MAIN).unwrap();
    fs::write(dir.join("shapes.imud"), SHAPES).unwrap();
    fs::write(dir.join("counts.imud"), COUNTS).unwrap();
    dir
}

fn isimud_with(dir: &Path, unit_size: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(dir)
        .env("ISIMUD_UNIT_SIZE", unit_size)
        .env("ISIMUD_CACHE", dir.join("cache"))
        .args(args)
        .output()
        .unwrap()
}

fn units_in(dir: &Path) -> usize {
    // Nothing is kept if `ISIMUD_CLANG` is set.
    let files = fs::read_dir(dir.join("cache"))
        .into_iter()
        .flatten()
        .flatten();
    let is_unit = |file: &fs::DirEntry| file.file_name().to_string_lossy().starts_with("unit-");
    files.filter(is_unit).count()
}

#[test]
fn a_program_in_units_does_the_same() {
    let dir = project("builds_units");
    let whole = isimud_with(&dir, "1000000000", &["run", "main.imud"]);
    assert!(whole.status.success(), "{}", stderr(&whole));
    assert_eq!(units_in(&dir), 0);
    for args in [
        &["run", "main.imud"][..],
        &["run", "--release", "main.imud"],
    ] {
        let divided = isimud_with(&dir, "1", args);
        assert!(divided.status.success(), "{}", stderr(&divided));
        assert_eq!(stdout(&divided), stdout(&whole));
    }
    assert!(stdout(&whole).contains("caught no 7"));
}

#[test]
fn only_the_units_that_changed_are_compiled() {
    if std::env::var_os("ISIMUD_CLANG").is_some() {
        // Such a clang could do something else each time, so nothing is kept.
        return;
    }
    let dir = project("builds_changes");
    let build = || {
        let out = isimud_with(&dir, "1", &["run", "main.imud"]);
        assert!(out.status.success(), "{}", stderr(&out));
        units_in(&dir)
    };
    let first = build();
    assert!(first > 2, "{first}");
    assert_eq!(build(), first);
    let changed = COUNTS.replace("total += n", "total += n * 2");
    fs::write(dir.join("counts.imud"), changed).unwrap();
    assert_eq!(build(), first + 1);
}

#[test]
fn a_program_can_be_built_for_size() {
    let dir = project("builds_small");
    for (option, name) in [("--release", "fast"), ("--small", "small")] {
        let out = isimud_with(
            &dir,
            "1000000000",
            &["build", option, "main.imud", "-o", name],
        );
        assert!(out.status.success(), "{}", stderr(&out));
    }
    let size = |name: &str| fs::metadata(dir.join(name)).unwrap().len();
    assert!(size("small") <= size("fast"));
    let run = |name: &str| Command::new(dir.join(name)).output().unwrap();
    assert_eq!(stdout(&run("small")), stdout(&run("fast")));
    assert!(stdout(&run("small")).contains("caught no 7"));
}

#[test]
fn a_profile_tells_what_a_program_does_most() {
    let dir = project("builds_profile");
    let out = isimud_with(&dir, "1", &["profile", "main.imud"]);
    if stderr(&out).contains("llvm-profdata") {
        // It comes with LLVM, which not every machine with clang has.
        return;
    }
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).contains("caught no 7"));
    let place = Path::new("build").join("main.profile");
    assert!(stderr(&out).contains(place.to_str().unwrap()));
    let place = place.to_str().unwrap();
    let args = ["build", "--release", "--profile", place, "main.imud"];
    let built = isimud_with(&dir, "1", &args);
    assert!(built.status.success(), "{}", stderr(&built));
    let program = dir
        .join("build")
        .join("main")
        .with_extension(std::env::consts::EXE_EXTENSION);
    let again = Command::new(program).output().unwrap();
    assert_eq!(stdout(&again), stdout(&out));
}

#[test]
fn options_for_builds_that_do_not_fit_are_rejected() {
    let dir = project("builds_options");
    for (args, message) in [
        (
            &["build", "--release", "--small", "main.imud"][..],
            "`--release` cannot be combined with `--small`",
        ),
        (
            &["build", "--small", "main.imud", "--emit-llvm"],
            "`--small` cannot be combined with `--emit-llvm`",
        ),
        (
            &["build", "--profile", "x", "main.imud"],
            "`--profile` needs `--release` or `--small`",
        ),
        (
            &["build", "--release", "--profile", "nothing", "main.imud"],
            "there is no profile `nothing`",
        ),
    ] {
        let out = isimud_with(&dir, "1", args);
        assert!(!out.status.success());
        assert!(stderr(&out).contains(message), "{}", stderr(&out));
    }
}
