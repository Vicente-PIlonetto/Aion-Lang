//! Packages, and the C and Rust code of a project. Packages from Git come from folders of the
//! test, so nothing needs a network.

use super::*;

/// A folder with these files.
pub fn files(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = workdir(test);
    write_all(&dir, files);
    dir
}

fn write_all(dir: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

/// Runs `isimud` in a folder of the test. Packages that are downloaded stay in the test.
pub fn isimud_in(dir: &Path, folder: &str, args: &[&str]) -> Output {
    let mut args = args.to_vec();
    if is_release()
        && matches!(args.first(), Some(&"build" | &"run"))
        && !args.contains(&"--emit-llvm")
    {
        args.insert(1, "--release");
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
    command
        .current_dir(dir.join(folder))
        .env("ISIMUD_PACKAGES", dir.join("downloaded"))
        .args(args);
    command.output().unwrap()
}

pub fn works(out: &Output) -> String {
    assert!(out.status.success(), "{}{}", stdout(out), stderr(out));
    stdout(out).replace("\r\n", "\n")
}

pub fn fails(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "{}", stdout(out));
    stderr(out).replace('\\', "/")
}

fn git(dir: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    command.current_dir(dir).args([
        "-c",
        "user.name=test",
        "-c",
        "user.email=test@example.com",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "tag.gpgsign=false",
        "-c",
        "core.autocrlf=false",
    ]);
    let out = command.args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {}", stderr(&out));
    stdout(&out).trim().to_string()
}

/// Puts what a folder has into a repository, and returns the commit.
fn commit(dir: &Path) -> String {
    if !dir.join(".git").exists() {
        git(dir, &["init", "-q", "-b", "main"]);
    }
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "test"]);
    git(dir, &["rev-parse", "HEAD"])
}

fn url(dir: &Path) -> String {
    let path = dir.canonicalize().unwrap();
    let path = path.to_str().unwrap().trim_start_matches(r"\\?\");
    let path = path.replace('\\', "/");
    format!(
        "file://{}{path}",
        if path.starts_with('/') { "" } else { "/" }
    )
}

const SHAPES: [(&str, &str); 3] = [
    (
        "shapes/isimud.toml",
        "[package]\nname = \"shapes\"\nversion = \"1.2.0\"\nlib = \"src/lib.imud\"\n",
    ),
    (
        "shapes/src/lib.imud",
        "import circle\npublic fn area(r: int): return circle.squared(r) * 3\nfn hidden(): return 1\n",
    ),
    (
        "shapes/src/circle.imud",
        "public fn squared(r: int): return r * r\n",
    ),
];

#[test]
fn a_package_in_a_folder_is_imported_by_name() {
    let dir = files("packages_folder", &SHAPES);
    write_all(
        &dir,
        &[
            (
                "app/isimud.toml",
                "[package]\nname = \"app\"\n\n[dependencies]\ngeo = { path = \"../shapes\" }\n",
            ),
            (
                "app/src/main.imud",
                "import geo\nimport geo.circle\nimport circle as mine\n\
                 println(geo.area(2), circle.squared(3), mine.squared(1))\n",
            ),
            // A module of the project with the name of one inside the package.
            (
                "app/src/circle.imud",
                "public fn squared(r: int): return 0 - r\n",
            ),
            (
                "app/tests/geo.imud",
                "import geo.{area}\nfn test_area(): assert(area(1) == 3)\n",
            ),
        ],
    );
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "12 9 -1\n");
    assert_eq!(
        works(&isimud_in(&dir, "app", &["run", "src/main.imud"])),
        "12 9 -1\n"
    );
    works(&isimud_in(&dir, "app", &["check"]));
    assert!(works(&isimud_in(&dir, "app", &["test"])).contains("1 passed"));
    // What the package has inside is not that of the project.
    assert!(!dir.join("app/isimud.lock").exists());

    let main = dir.join("app/src/main.imud");
    fs::write(&main, "import geo\ngeo.hidden()\n").unwrap();
    let error = fails(&isimud_in(&dir, "app", &["check"]));
    assert!(error.contains("`hidden` of module `shapes`"), "{error}");
    fs::write(&main, "import geo.square\n").unwrap();
    let error = fails(&isimud_in(&dir, "app", &["check"]));
    assert!(
        error.contains("package `geo` has no module `square`"),
        "{error}"
    );
    fs::write(&main, "import geo\nprintln(geo.area(1))\n").unwrap();
    fs::write(dir.join("app/src/geo.imud"), "").unwrap();
    let error = fails(&isimud_in(&dir, "app", &["check"]));
    assert!(
        error.contains("`geo` is both a package and a module of this project"),
        "{error}"
    );
    fs::remove_file(dir.join("app/src/geo.imud")).unwrap();

    // Errors of the package say where they are.
    fs::write(
        dir.join("shapes/src/circle.imud"),
        "public fn squared(r: int): return x\n",
    )
    .unwrap();
    let error = fails(&isimud_in(&dir, "app", &["check"]));
    assert!(error.contains("../shapes/src/circle.imud:1:"), "{error}");
}

#[test]
fn warnings_of_packages_are_not_shown() {
    let library = "levelDefine: low\nimport std.memory\npublic fn void lose() {\n\
                   let p: *i32 = memory.alloc::<i32>(1)\nunsafe { p[0] = 1 }\n}\n";
    let dir = files(
        "package_warnings",
        &[
            (
                "shapes/isimud.toml",
                "[package]\nname = \"shapes\"\nlib = \"lib.imud\"\n",
            ),
            ("shapes/lib.imud", library),
            (
                "app/isimud.toml",
                "[package]\nname = \"app\"\nmain = \"main.imud\"\n\n[dependencies]\n\
                 shapes = { path = \"../shapes\" }\n",
            ),
            (
                "app/main.imud",
                "import shapes\nshapes.lose()\nprintln(1)\n",
            ),
        ],
    );
    let out = isimud_in(&dir, "app", &["check", "--strict"]);
    works(&out);
    assert_eq!(stderr(&out), "");
    let own = isimud_in(&dir, "shapes", &["check", "--strict"]);
    assert!(fails(&own).contains("nothing frees the memory of `p`"));
}

#[test]
fn a_library_is_checked_and_tested_but_does_not_run() {
    let dir = workdir("packages_library");
    let made = works(&isimud_in(&dir, ".", &["new", "shapes", "--lib"]));
    assert!(made.contains("Created src/lib.imud"), "{made}");
    assert_eq!(
        fs::read_to_string(dir.join("shapes/isimud.toml")).unwrap(),
        "[package]\nname = \"shapes\"\nlib = \"src/lib.imud\"\n"
    );
    works(&isimud_in(&dir, "shapes", &["check"]));
    assert!(works(&isimud_in(&dir, "shapes", &["test"])).contains("1 passed"));
    let error = fails(&isimud_in(&dir, "shapes", &["run"]));
    assert!(error.contains("`shapes` is a library"), "{error}");
    for level in ["medium", "low"] {
        works(&isimud_in(
            &dir,
            ".",
            &["new", level, "--lib", "--level", level],
        ));
        assert!(works(&isimud_in(&dir, level, &["test"])).contains("1 passed"));
    }
}

#[test]
fn packages_only_see_what_they_ask_for() {
    let dir = files("packages_nested", &SHAPES);
    write_all(
        &dir,
        &[
            (
                "house/isimud.toml",
                "[package]\nname = \"house\"\nlib = \"lib.imud\"\n[dependencies]\nshapes = { path = \"../shapes\" }\n",
            ),
            (
                "house/lib.imud",
                "import shapes\npublic fn floor(): return shapes.area(10)\n",
            ),
            (
                "app/isimud.toml",
                "[package]\nname = \"app\"\n[dependencies]\nhouse = { path = \"../house\" }\n",
            ),
            (
                "app/src/main.imud",
                "import house\nprintln(house.floor())\n",
            ),
        ],
    );
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "300\n");
    fs::write(dir.join("app/src/main.imud"), "import shapes\n").unwrap();
    let error = fails(&isimud_in(&dir, "app", &["check"]));
    assert!(error.contains("cannot find module `shapes`"), "{error}");

    // Another package with the same name.
    write_all(
        &dir,
        &[
            (
                "other/isimud.toml",
                "[package]\nname = \"shapes\"\nlib = \"lib.imud\"\n",
            ),
            ("other/lib.imud", ""),
            (
                "app/isimud.toml",
                "[package]\nname = \"app\"\n[dependencies]\nhouse = { path = \"../house\" }\nshapes = { path = \"../other\" }\n",
            ),
        ],
    );
    let error = fails(&isimud_in(&dir, "app", &["check"]));
    assert!(
        error.contains("two packages are called `shapes`"),
        "{error}"
    );
}

#[test]
fn a_package_from_git_stays_at_its_commit() {
    let dir = files("packages_git", &SHAPES);
    let shapes = dir.join("shapes");
    let first = commit(&shapes);
    git(&shapes, &["tag", "v1"]);
    works(&isimud_in(&dir, ".", &["new", "app", "--no-git"]));
    let main = "import shapes\nprintln(shapes.area(2))\n";
    fs::write(dir.join("app/src/main.imud"), main).unwrap();

    let url = url(&shapes);
    let added = works(&isimud_in(&dir, "app", &["add", &url]));
    assert!(added.contains("Added `shapes` 1.2.0"), "{added}");
    let manifest = fs::read_to_string(dir.join("app/isimud.toml")).unwrap();
    assert!(
        manifest.ends_with(&format!(
            "\n[dependencies]\nshapes = {{ git = \"{url}\" }}\n"
        )),
        "{manifest}"
    );
    let lock = || fs::read_to_string(dir.join("app/isimud.lock")).unwrap();
    assert!(
        lock().contains(&format!("commit = \"{first}\"")),
        "{}",
        lock()
    );
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "12\n");

    // A newer commit changes nothing until it is asked for.
    fs::write(
        shapes.join("src/circle.imud"),
        "public fn squared(r: int): return 1000\n",
    )
    .unwrap();
    let second = commit(&shapes);
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "12\n");
    // Also for someone who has nothing downloaded.
    fs::remove_dir_all(dir.join("downloaded")).unwrap();
    works(&isimud_in(&dir, "app", &["fetch"]));
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "12\n");
    works(&isimud_in(&dir, "app", &["fetch", "--update"]));
    assert!(lock().contains(&second));
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "3000\n");

    // What is downloaded is used without looking at the repository.
    fs::rename(&shapes, dir.join("moved")).unwrap();
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "3000\n");
    let error = fails(&isimud_in(&dir, "app", &["fetch", "--update"]));
    assert!(error.contains("cannot download"), "{error}");
    fs::rename(dir.join("moved"), &shapes).unwrap();

    works(&isimud_in(&dir, "app", &["remove", "shapes"]));
    assert!(
        !fs::read_to_string(dir.join("app/isimud.toml"))
            .unwrap()
            .contains("shapes")
    );
    works(&isimud_in(
        &dir,
        "app",
        &["add", &url, "--tag", "v1", "--name", "geo"],
    ));
    fs::write(
        dir.join("app/src/main.imud"),
        "import geo\nprintln(geo.area(2))\n",
    )
    .unwrap();
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "12\n");
    assert!(
        lock().contains("tag = \"v1\"") && !lock().contains(&second),
        "{}",
        lock()
    );

    let error = fails(&isimud_in(
        &dir,
        "app",
        &["add", &url, "--tag", "v9", "--name", "x"],
    ));
    assert!(error.contains("cannot download"), "{error}");
    assert!(
        !fs::read_to_string(dir.join("app/isimud.toml"))
            .unwrap()
            .contains("v9")
    );
    let error = fails(&isimud_in(&dir, "app", &["remove", "shapes"]));
    assert!(error.contains("no dependency `shapes`"), "{error}");
}

#[test]
fn an_editor_downloads_nothing() {
    let dir = files("packages_editor", &SHAPES);
    commit(&dir.join("shapes"));
    write_all(
        &dir,
        &[
            (
                "app/isimud.toml",
                &format!(
                    "[package]\nname = \"app\"\n[dependencies]\nshapes = {{ git = \"{}\" }}\n",
                    url(&dir.join("shapes"))
                ),
            ),
            (
                "app/src/main.imud",
                "import shapes\nprintln(shapes.area(2))\n",
            ),
        ],
    );
    let ask = ["check", "--json", "--module", "src/main.imud"];
    let out = isimud_in(&dir, "app", &ask);
    assert!(
        stdout(&out).contains("run `isimud fetch`"),
        "{}",
        stdout(&out)
    );
    assert!(!dir.join("downloaded").exists());
    works(&isimud_in(&dir, "app", &["fetch"]));
    works(&isimud_in(&dir, "app", &ask));
    let found = works(&isimud_in(
        &dir,
        "app",
        &["complete", "src/main.imud", "--at", "1:8"],
    ));
    assert!(
        found.contains("\"label\":\"shapes\",\"kind\":\"module\""),
        "{found}"
    );
}

#[test]
fn a_package_from_git_stays_inside_its_folder() {
    let dir = files("packages_inside", &SHAPES);
    write_all(
        &dir,
        &[
            (
                "many/one/isimud.toml",
                "[package]\nname = \"one\"\nlib = \"lib.imud\"\n",
            ),
            ("many/one/lib.imud", "public fn get(): return 1\n"),
            (
                "many/isimud.toml",
                "[package]\nname = \"many\"\nlib = \"lib.imud\"\n[dependencies]\none = { path = \"one\" }\n",
            ),
            (
                "many/lib.imud",
                "import one\npublic fn get(): return one.get() + 1\n",
            ),
            ("app/src/main.imud", "import many\nprintln(many.get())\n"),
        ],
    );
    let many = dir.join("many");
    commit(&many);
    let manifest = |rest: &str| format!("[package]\nname = \"app\"\n[dependencies]\n{rest}\n");
    let git = manifest(&format!("many = {{ git = \"{}\" }}", url(&many)));
    write_all(&dir, &[("app/isimud.toml", &git)]);
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "2\n");

    let outside = fs::read_to_string(many.join("isimud.toml"))
        .unwrap()
        .replace("\"one\" }", "\"../../../../shapes\" }");
    fs::write(many.join("isimud.toml"), outside).unwrap();
    commit(&many);
    let error = fails(&isimud_in(&dir, "app", &["fetch", "--update"]));
    assert!(error.contains("outside of its repository"), "{error}");

    for (dependency, message) in [
        (
            "x = { git = \"http://example.com/x\" }",
            "has to start with `https://`",
        ),
        (
            "x = { git = \"ext::sh -c id\" }",
            "has to start with `https://`",
        ),
        (
            "x = { git = \"--upload-pack=id\" }",
            "has to start with `https://`",
        ),
        (
            "x = { git = \"https://a.b/x\", tag = \"--x\" }",
            "is not the name of a tag",
        ),
        (
            "x = { git = \"https://a.b/x\", tag = \"a\", branch = \"b\" }",
            "only one of",
        ),
        (
            "x = { git = \"https://a.b/x\", rev = \"main\" }",
            "needs the 40 digits",
        ),
        (
            "x = { path = \"../none\" }",
            "there is no `../none/isimud.toml`",
        ),
        (
            "x = { path = \"../shapes\", git = \"https://a.b/x\" }",
            "either `path` or `git`",
        ),
        ("x = \"1.0\"", "there is no registry of packages yet"),
        (
            "std = { path = \"../shapes\" }",
            "`std` is the standard library",
        ),
        (
            "my-x = { path = \"../shapes\" }",
            "`my-x` cannot be the name of an import",
        ),
        (
            "x = { path = \"../shapes\", fast = true }",
            "unknown key `fast`",
        ),
    ] {
        write_all(&dir, &[("app/isimud.toml", &manifest(dependency))]);
        let error = fails(&isimud_in(&dir, "app", &["build"]));
        assert!(error.contains(message), "{dependency}: {error}");
    }
}

#[test]
fn the_c_code_of_a_project_is_built_once() {
    let dir = files(
        "packages_c",
        &[
            (
                "app/isimud.toml",
                "[package]\nname = \"app\"\n[c]\nsources = [\n    \"native/*.c\", # all\n]\ninclude = [\"native/include\"]\nlibraries = [\"m\"]\n",
            ),
            (
                "app/src/main.imud",
                "levelDefine: low\n\nextern \"C\" {\n    fn i32 twice(x: i32);\n    fn i32 more(x: i32);\n}\n\nfn main() {\n    unsafe { println(twice(4) + more(1)); }\n}\n",
            ),
            (
                "app/native/a.c",
                "#include \"factor.h\"\nint twice(int x) { return x * FACTOR; }\n",
            ),
            ("app/native/a.cpp", ""),
            ("app/native/b.c", "int more(int x) { return x + 100; }\n"),
            ("app/native/include/factor.h", "#define FACTOR 2\n"),
        ],
    );
    let run = || works(&isimud_in(&dir, "app", &["run"]));
    assert_eq!(run(), "109\n");
    let objects = || {
        let mut found: Vec<_> = fs::read_dir(dir.join("app/build/c"))
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| entry.path().extension().is_some_and(|end| end == "o"))
            .map(|entry| {
                (
                    entry.file_name(),
                    entry.metadata().unwrap().modified().unwrap(),
                )
            })
            .collect();
        found.sort();
        found
    };
    let first = objects();
    assert_eq!(first.len(), 2);
    assert_eq!(run(), "109\n");
    assert_eq!(objects(), first);

    // Only what uses a header is built again when it changes.
    fs::write(
        dir.join("app/native/include/factor.h"),
        "#define FACTOR 3\n",
    )
    .unwrap();
    assert_eq!(run(), "113\n");
    let second = objects();
    let same = first.iter().filter(|object| second.contains(object));
    assert_eq!((second.len(), same.count()), (2, 1));

    fs::write(
        dir.join("app/native/b.c"),
        "int more(int x) { return y; }\n",
    )
    .unwrap();
    let error = fails(&isimud_in(&dir, "app", &["build"]));
    assert!(error.contains("native/b.c:1:"), "{error}");
    works(&isimud_in(&dir, "app", &["clean"]));
    assert!(!dir.join("app/build").exists());
    assert!(dir.join("app/src/main.imud").exists());

    for (section, message) in [
        (
            "[c]\nsources = [\"none/*.c\"]",
            "`none/*.c` leads to no file",
        ),
        ("[c]\nsources = [\"native/a.cpp\"]", "only C and assembly"),
        (
            "[c]\nsources = [\"../x.c\"]",
            "cannot leave the folder of the package",
        ),
        (
            "[c]\nsources = [\"native/a.c\"]\nflags = [\"-O3\"]",
            "unknown key `flags`",
        ),
        (
            "[c]\nsources = [\"native/a.c\"]\nlibraries = [\"-x\"]",
            "is not the name of a library",
        ),
        ("[c]\nsources = \"native/a.c\"", "needs a list of texts"),
    ] {
        let text = format!("[package]\nname = \"app\"\n{section}\n");
        fs::write(dir.join("app/isimud.toml"), text).unwrap();
        let error = fails(&isimud_in(&dir, "app", &["build"]));
        assert!(error.contains(message), "{section}: {error}");
    }
}

fn rust_crate(folder: &str, name: &str, function: &str, body: &str) -> [(String, String); 3] {
    [
        (
            format!("{folder}/Cargo.toml"),
            // The tests are inside the workspace of the compiler.
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
            ),
        ),
        (
            format!("{folder}/Cargo.lock"),
            format!("version = 4\n\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
        ),
        (
            format!("{folder}/src/lib.rs"),
            format!(
                "#[unsafe(no_mangle)]\npub extern \"C\" fn {function}(x: i64) -> i64 {{ {body} }}\n"
            ),
        ),
    ]
}

#[test]
fn rust_and_c_of_packages_are_built_with_the_project() {
    let dir = workdir("packages_rust");
    let sum = "(1..=x).map(|n| n.to_string().len() as i64).sum()";
    let crates = [
        rust_crate("app/native/fast", "fast-digits", "digits", sum),
        rust_crate(
            "tools/native",
            "tools",
            "cube",
            "let all = vec![x; 3]; all.iter().product()",
        ),
    ];
    for (name, text) in crates.iter().flatten() {
        write_all(&dir, &[(name, text)]);
    }
    let tools = "[package]\nname = \"tools\"\nlib = \"lib.imud\"\n[rust]\ncrates = [\"native\"]\n[c]\nsources = [\"half.c\"]\n";
    let main = "import wrapped\nimport tools\nprintln(wrapped.count(12), tools.third_power(3), tools.halved(8))\n";
    write_all(
        &dir,
        &[
            ("tools/isimud.toml", tools),
            (
                "tools/lib.imud",
                "levelDefine: low\n\nextern \"C\" {\n    fn i64 cube(x: i64);\n    fn i64 half(x: i64);\n}\n\npublic fn i64 third_power(x: i64) { unsafe { return cube(x); } }\npublic fn i64 halved(x: i64) { unsafe { return half(x); } }\n",
            ),
            (
                "tools/half.c",
                "#include <stdint.h>\nint64_t half(int64_t x) { return x / 2; }\n",
            ),
            (
                "app/isimud.toml",
                "[package]\nname = \"app\"\n[rust]\ncrates = [\"native/fast\"]\n[dependencies]\ntools = { path = \"../tools\" }\n",
            ),
            (
                "app/src/wrapped.imud",
                "levelDefine: low\n\nextern \"C\" { fn i64 digits(x: i64); }\n\npublic fn i64 count(x: i64) { unsafe { return digits(x); } }\n",
            ),
            ("app/src/main.imud", main),
        ],
    );
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "15 27 4\n");
    // Nothing is written into a package.
    assert!(!dir.join("tools/native/target").exists());
    assert!(!dir.join("tools/build").exists());

    let lib = dir.join("app/native/fast/src/lib.rs");
    fs::write(&lib, "fn broken( {}\n").unwrap();
    let error = fails(&isimud_in(&dir, "app", &["build"]));
    assert!(error.contains("Cargo could not build"), "{error}");
    fs::write(&lib, &crates[0][2].1).unwrap();

    // Building downloaded Rust can run any code, so the project has to allow it.
    commit(&dir.join("tools"));
    let manifest = |more: &str| {
        format!(
            "[package]\nname = \"app\"\n[rust]\ncrates = [\"native/fast\"]\n[dependencies]\ntools = {{ git = \"{}\"{more} }}\n",
            url(&dir.join("tools"))
        )
    };
    fs::write(dir.join("app/isimud.toml"), manifest("")).unwrap();
    let error = fails(&isimud_in(&dir, "app", &["build"]));
    assert!(error.contains("`allow-build = true`"), "{error}");
    assert!(error.contains("/tools at "), "{error}");
    works(&isimud_in(&dir, "app", &["check"]));
    fs::write(
        dir.join("app/isimud.toml"),
        manifest(", allow-build = true"),
    )
    .unwrap();
    assert_eq!(works(&isimud_in(&dir, "app", &["run"])), "15 27 4\n");
}
