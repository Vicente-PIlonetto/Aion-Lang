//! Folders with an `isimud.toml`.

use super::*;

#[test]
fn a_project_needs_no_file() {
    let dir = workdir("project");
    let made = isimud(&dir, &["new", "my-app"]);
    assert_eq!(stderr(&made), "");
    assert!(stdout(&made).contains("The project `my-app` is ready."));
    let app = dir.join("my-app");
    let read = |path: &str| fs::read_to_string(app.join(path)).unwrap();
    assert_eq!(
        read("isimud.toml"),
        "[package]\nname = \"my-app\"\nmain = \"src/main.imud\"\n"
    );
    assert_eq!(read(".gitignore"), "/build/\n");
    // The tests run inside the repository of the compiler.
    assert!(!app.join(".git").exists());

    assert_eq!(stdout(&isimud(&app, &["run"])), "Hello, Isimud!\n");
    assert!(isimud(&app, &["check"]).status.success());
    // It also works from inside, and builds in the same place.
    let built = isimud(&app.join("src"), &["build"]);
    assert!(built.status.success(), "{}", stderr(&built));
    let name = format!("build/my-app{}", std::env::consts::EXE_SUFFIX);
    let out = Command::new(app.join(name)).output().unwrap();
    assert_eq!(stdout(&out), "Hello, Isimud!\n");

    let program = "levelDefine: high\nimport std.env\nprintln(env.args())\n";
    fs::write(app.join("src/main.imud"), program).unwrap();
    assert_eq!(
        stdout(&isimud(&app, &["run", "--", "a", "--b"])),
        "[\"a\", \"--b\"]\n"
    );
    assert_eq!(stdout(&isimud(&app, &["run", "--"])), "[]\n");

    fs::write(app.join("src/main.imud"), "println(x)\n").unwrap();
    let wrong = isimud(&app, &["check"]);
    assert!(
        stderr(&wrong)
            .replace('\\', "/")
            .contains("--> src/main.imud:1:9"),
        "{}",
        stderr(&wrong)
    );
    fs::write(app.join("isimud.toml"), "[package]\nspeed = \"1\"\n").unwrap();
    for command in ["run", "build", "check"] {
        let out = isimud(&app, &[command]);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(
            stderr(&out),
            "error: `isimud.toml`: line 2: unknown key `speed`; there are `name`, `version`, `main` and `lib`\n"
        );
    }
}

#[test]
fn a_project_keeps_what_is_there() {
    let dir = workdir("project_here");
    fs::write(dir.join("main.imud"), "println(\"mine\")\n").unwrap();
    fs::write(dir.join(".gitignore"), "*.log").unwrap();
    let made = isimud(&dir, &["init"]);
    assert!(made.status.success(), "{}", stderr(&made));
    assert!(stdout(&made).contains("Kept    main.imud"));
    assert_eq!(stdout(&isimud(&dir, &["run"])), "mine\n");
    assert!(!dir.join("src").exists());
    assert_eq!(
        fs::read_to_string(dir.join(".gitignore")).unwrap(),
        "*.log\n/build/\n"
    );

    for (args, code, message) in [
        (&["init"][..], 1, "`./isimud.toml` already exists"),
        (&["new", "."], 1, "`.` already exists; run `isimud init`"),
        (&["new"], 2, "`isimud new` needs the name of a folder"),
        (&["init", "--level", "top"], 2, "`--level` needs `high`"),
        (&["init", "--fast"], 2, "unknown option `--fast`"),
        (&["init", "a", "b"], 2, "unexpected argument `b`"),
        (&["init", "my app"], 1, "Choose one with `--name`"),
    ] {
        let out = isimud(&dir, args);
        assert_eq!(out.status.code(), Some(code), "{args:?}");
        let text = stderr(&out).replace('\\', "/");
        assert!(text.contains(message), "{args:?}: {text}");
    }
    assert!(!dir.join("my app").exists());

    for level in ["medium", "low"] {
        let args = ["init", "my app", "--name", level, "--level", level];
        let made = isimud(&dir, &args);
        assert!(made.status.success(), "{}", stderr(&made));
        let app = dir.join("my app");
        assert_eq!(stdout(&isimud(&app, &["run"])), "Hello, Isimud!\n");
        let text = fs::read_to_string(app.join("src/main.imud")).unwrap();
        assert!(text.starts_with(&format!("levelDefine: {level}\n")));
        fs::remove_dir_all(app).unwrap();
    }
}

#[test]
fn a_project_starts_a_repository() {
    let dir = std::env::temp_dir().join(format!("isimud-init-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let with = isimud(&dir, &["new", "with"]);
    let without = isimud(&dir, &["new", "without", "--no-git"]);
    let found = (
        dir.join("with/.git").exists(),
        dir.join("without/.git").exists(),
    );
    fs::remove_dir_all(&dir).unwrap();
    assert!(with.status.success() && without.status.success());
    assert!(stdout(&with).contains("Started a Git repository"));
    assert_eq!(found, (true, false));
}
