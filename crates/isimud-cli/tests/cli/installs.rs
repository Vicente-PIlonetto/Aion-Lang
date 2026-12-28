//! Packages of pip and npm that a project asks for in its `isimud.toml`. They come from a folder
//! and from a server of the test, so nothing needs a network.

use super::packages::{fails, files, works};
use super::*;
use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};

/// Makes wheels: `greet` 1.0.0 and 2.0.0, which use `words`, and `source` only as source.
const WHEELS: &str = r#"
import os, sys, tarfile, io, zipfile
os.makedirs("wheels")
def wheel(name, version, code, needs=()):
    info = f"{name}-{version}.dist-info"
    lines = [f"Metadata-Version: 2.1", f"Name: {name}", f"Version: {version}"]
    lines += [f"Requires-Dist: {need}" for need in needs]
    with zipfile.ZipFile(f"wheels/{name}-{version}-py3-none-any.whl", "w") as file:
        file.writestr(f"{name}.py", code)
        file.writestr(f"{info}/METADATA", "\n".join(lines) + "\n")
        file.writestr(f"{info}/WHEEL", "Wheel-Version: 1.0\nRoot-Is-Purelib: true\nTag: py3-none-any\n")
        file.writestr(f"{info}/RECORD", "")
wheel("words", "1.0.0", "hello = 'Hello'\n")
wheel("words", "1.1.0", "hello = 'Hi'\n")
for version in "1.0.0", "2.0.0":
    code = f"import words\ndef greet(name): return f'{{words.hello}}, {{name}}! {version}'\n"
    wheel("greet", version, code, ["words>=1"])
with tarfile.open("wheels/source-1.0.0.tar.gz", "w:gz") as file:
    text = b"open('ran', 'w')\n"
    entry = tarfile.TarInfo("source-1.0.0/setup.py")
    entry.size = len(text)
    file.addfile(entry, io.BytesIO(text))
"#;

/// A registry with `shout` 1.0.0 and 2.1.0, which use `@test/words`. Its script must not run.
const REGISTRY: &str = r#"
const { execFileSync } = require('child_process'), fs = require('fs'), http = require('http');
const packages = {};
function add(name, version, text, more = {}) {
  const folder = `made/${name.replace('/', '-')}-${version}`;
  fs.mkdirSync(folder, { recursive: true });
  const data = { name, version, main: 'index.js', ...more };
  fs.writeFileSync(`${folder}/package.json`, JSON.stringify(data));
  fs.writeFileSync(`${folder}/index.js`, text);
  const isWindows = process.platform === 'win32';
  const out = execFileSync(isWindows ? 'npm.cmd' : 'npm', ['pack', '--json', '--ignore-scripts'],
    { cwd: folder, shell: isWindows, env: { ...process.env, npm_config_cache: process.cwd() + '/cache' } });
  let packed = JSON.parse(out);
  packed = Array.isArray(packed) ? packed[0] : Object.values(packed)[0];
  const file = `${folder}/${packed.filename}`;
  const known = packages[name] ??= { name, 'dist-tags': {}, versions: {} };
  known['dist-tags'].latest = version;
  known.versions[version] = { ...data, dist: { integrity: packed.integrity, file } };
}
add('@test/words', '1.0.0', "exports.loud = (text) => text.toUpperCase() + '!';");
for (const version of ['1.0.0', '2.1.0']) {
  add('shout', version, `const { loud } = require('@test/words');
exports.shout = (text) => loud(text) + ' ${version}';`, {
    dependencies: { '@test/words': '^1.0.0' },
    scripts: { postinstall: 'node -e "fs.writeFileSync(\'ran\', \'\')"' }, hasInstallScript: true,
  });
}
const server = http.createServer((request, response) => {
  const name = decodeURIComponent(request.url.slice(1));
  if (name.startsWith('made/')) return response.end(fs.readFileSync(name));
  if (!packages[name]) { response.statusCode = 404; return response.end('{}'); }
  const found = structuredClone(packages[name]);
  for (const one of Object.values(found.versions)) {
    one.dist.tarball = `http://127.0.0.1:${server.address().port}/${one.dist.file}`;
  }
  response.end(JSON.stringify(found));
});
server.listen(0, '127.0.0.1', () => console.log(server.address().port));
"#;

const APP: (&str, &str) = ("app/isimud.toml", "[package]\nname = \"app\"\n");

/// Runs `isimud` in the project, with only the packages of the test.
fn isimud_app(dir: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_isimud"));
    command.current_dir(dir.join("app")).args(args);
    command.env_remove("VIRTUAL_ENV");
    command.env("ISIMUD_PACKAGES", dir.join("downloaded"));
    command.env("PIP_CONFIG_FILE", dir.join("none"));
    command.env("PIP_NO_INDEX", "1");
    command.env("PIP_FIND_LINKS", dir.join("wheels"));
    command.env("npm_config_cache", dir.join("cache"));
    if let Ok(port) = fs::read_to_string(dir.join("port")) {
        command.env("npm_config_registry", format!("http://127.0.0.1:{port}/"));
    }
    command.output().unwrap()
}

fn python_app(test: &str, program: &str) -> PathBuf {
    let dir = files(test, &[APP, ("app/src/main.imud", program)]);
    let python = if cfg!(windows) { "python" } else { "python3" };
    let made = Command::new(python)
        .current_dir(&dir)
        .args(["-c", WHEELS])
        .output();
    works(&made.unwrap());
    dir
}

/// Ends the server with the test.
struct Registry(Child);

impl Drop for Registry {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn javascript_app(test: &str, program: &str) -> (PathBuf, Registry) {
    let dir = files(test, &[APP, ("app/src/main.imud", program)]);
    fs::write(dir.join("registry.js"), REGISTRY).unwrap();
    let mut command = Command::new("node");
    command.current_dir(&dir).arg("registry.js");
    let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
    let mut port = String::new();
    let output = child.stdout.take().unwrap();
    let registry = Registry(child);
    BufReader::new(output).read_line(&mut port).unwrap();
    fs::write(dir.join("port"), port.trim()).unwrap();
    (dir, registry)
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join("app").join(name))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn packages_of_python_are_installed_for_the_project() {
    let program = "import python.greet\nprintln(greet.greet(\"Ana\"))\n";
    let dir = python_app("installs_python", program);
    let out = works(&isimud_app(
        &dir,
        &["add", "python.greet", "--version", "1.0.0"],
    ));
    assert_eq!(
        out,
        "Added `greet` 1.0.0. Use it with: import python.greet\n"
    );
    assert_eq!(
        read(&dir, "isimud.toml"),
        "[package]\nname = \"app\"\n\n[python]\ngreet = \"1.0.0\"\n"
    );
    let lock = read(&dir, "python.lock");
    assert!(lock.contains("\ngreet==1.0.0\nwords==1.1.0\n"), "{lock}");
    assert_eq!(works(&isimud_app(&dir, &["run"])), "Hi, Ana! 1.0.0\n");

    // Someone else gets the versions of the lock, and not newer ones.
    fs::remove_dir_all(dir.join("app/.venv")).unwrap();
    let older = lock.replace("words==1.1.0", "words==1.0.0");
    fs::write(dir.join("app/python.lock"), &older).unwrap();
    assert_eq!(works(&isimud_app(&dir, &["run"])), "Hello, Ana! 1.0.0\n");
    assert_eq!(read(&dir, "python.lock"), older);
    // Nothing is asked of pip again.
    assert_eq!(stderr(&isimud_app(&dir, &["run"])), "");
    // A folder inside the project is as good as its own.
    let program = format!("greeter{}", std::env::consts::EXE_SUFFIX);
    works(&isimud_app(
        &dir,
        &["build", "src/main.imud", "-o", &program],
    ));
    let mut command = Command::new(dir.join("app").join(program));
    let out = command
        .current_dir(dir.join("app/src"))
        .env_remove("VIRTUAL_ENV");
    let out = out.output().unwrap();
    assert_eq!(
        (works(&out), stderr(&out)),
        ("Hello, Ana! 1.0.0\n".to_string(), String::new())
    );

    let toml = read(&dir, "isimud.toml").replace("\"1.0.0\"", "\">=1\"");
    fs::write(dir.join("app/isimud.toml"), toml).unwrap();
    assert_eq!(works(&isimud_app(&dir, &["run"])), "Hello, Ana! 1.0.0\n");
    let out = works(&isimud_app(&dir, &["fetch", "--update"]));
    assert_eq!(out, "greet 2.0.0, from pip\nwords 1.1.0, from pip\n");
    assert_eq!(works(&isimud_app(&dir, &["run"])), "Hi, Ana! 2.0.0\n");

    let out = works(&isimud_app(&dir, &["remove", "python.greet"]));
    assert_eq!(out, "Removed `python.greet`.\n");
    assert!(!dir.join("app/.venv").exists());
    assert!(!dir.join("app/python.lock").exists());
}

#[test]
fn a_package_of_python_without_a_version_is_the_newest() {
    let dir = python_app("installs_newest", "println(1)\n");
    works(&isimud_app(&dir, &["add", "python.greet"]));
    assert!(read(&dir, "isimud.toml").ends_with("[python]\ngreet = \">=2.0.0\"\n"));
    let error = fails(&isimud_app(&dir, &["add", "python.greet"]));
    assert!(error.contains("there is already a package `greet` of Python"));

    let before = read(&dir, "isimud.toml");
    let error = fails(&isimud_app(&dir, &["add", "python.nothing-like-it"]));
    assert!(error.contains("pip cannot install"), "{error}");
    // One that has to be built could run anything, so it needs a permission.
    let error = fails(&isimud_app(&dir, &["add", "python.source"]));
    assert!(error.contains("--allow-build"), "{error}");
    assert!(!dir.join("app/ran").exists());
    assert_eq!(read(&dir, "isimud.toml"), before);
}

#[test]
fn an_environment_of_someone_else_stays() {
    let dir = python_app("installs_other", "println(1)\n");
    let modules = [("app/.venv/mine", "1"), ("app/node_modules/mine", "1")];
    for (name, text) in modules {
        fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
        fs::write(dir.join(name), text).unwrap();
    }
    let error = fails(&isimud_app(&dir, &["add", "python.greet"]));
    assert!(error.contains("`.venv` was not made by isimud"), "{error}");
    let error = fails(&isimud_app(&dir, &["add", "javascript.shout"]));
    assert!(
        error.contains("`node_modules` was not made by isimud"),
        "{error}"
    );
    assert!(modules.iter().all(|(name, _)| dir.join(name).exists()));
    fs::write(dir.join("app/package.json"), "{}").unwrap();
    let error = fails(&isimud_app(&dir, &["add", "javascript.shout"]));
    assert!(error.contains("`npm install shout`"), "{error}");
}

#[test]
fn packages_of_javascript_are_installed_for_the_project() {
    let program = "import javascript.shout\nimport javascript.own\n\
                   println(shout.shout(\"hey\"), own.twice(\"ho\"))\n";
    let (dir, _registry) = javascript_app("installs_javascript", program);
    // Files of the program find the packages too.
    let own =
        "import { shout } from 'shout';\nexport const twice = (text) => shout(text + text);\n";
    fs::write(dir.join("app/own.mjs"), own).unwrap();
    let out = works(&isimud_app(
        &dir,
        &["add", "javascript.shout", "--version", "1.0.0"],
    ));
    assert_eq!(
        out,
        "Added `shout` 1.0.0. Use it with: import javascript.shout\n"
    );
    assert_eq!(
        works(&isimud_app(&dir, &["run"])),
        "HEY! 1.0.0 HOHO! 1.0.0\n"
    );
    assert!(!dir.join("app/node_modules/shout/ran").exists());
    let lock = read(&dir, "javascript.lock");
    assert!(
        lock.contains("sha512-") && lock.contains("@test/words"),
        "{lock}"
    );

    fs::remove_dir_all(dir.join("app/node_modules")).unwrap();
    assert_eq!(
        works(&isimud_app(&dir, &["run"])),
        "HEY! 1.0.0 HOHO! 1.0.0\n"
    );
    assert_eq!(read(&dir, "javascript.lock"), lock);
    assert_eq!(stderr(&isimud_app(&dir, &["run"])), "");

    works(&isimud_app(&dir, &["remove", "javascript.shout"]));
    assert!(!dir.join("app/node_modules").exists());
    works(&isimud_app(&dir, &["add", "javascript.shout"]));
    assert!(read(&dir, "isimud.toml").ends_with("[javascript]\nshout = \"^2.1.0\"\n"));
    works(&isimud_app(&dir, &["add", "javascript.@test/words"]));
    assert!(read(&dir, "isimud.toml").ends_with("\"@test/words\" = \"^1.0.0\"\n"));
    let out = works(&isimud_app(&dir, &["fetch"]));
    assert_eq!(out, "@test/words 1.0.0, from npm\nshout 2.1.0, from npm\n");
}

#[test]
fn a_package_of_isimud_brings_those_that_it_needs() {
    let dir = python_app(
        "installs_through",
        "import hello\nprintln(hello.say(\"Bia\"))\n",
    );
    fs::create_dir_all(dir.join("hello/src")).unwrap();
    let toml = "[package]\nname = \"hello\"\nlib = \"src/lib.imud\"\n\n[python]\ngreet = \"*\"\n";
    fs::write(dir.join("hello/isimud.toml"), toml).unwrap();
    let text =
        "import python.greet\npublic fn say(name: string) -> string: return greet.greet(name)\n";
    fs::write(dir.join("hello/src/lib.imud"), text).unwrap();
    works(&isimud_app(&dir, &["add", "../hello"]));
    assert_eq!(works(&isimud_app(&dir, &["run"])), "Hi, Bia! 2.0.0\n");
}

#[test]
fn versions_and_names_are_checked() {
    let cases = [
        ("[python]\ngreet = \"1; rm\"", "is not a version"),
        ("[python]\n\"-r\" = \"1\"", "is not the name of a package"),
        (
            "[javascript]\n\"../x\" = \"1\"",
            "is not the name of a package",
        ),
        ("[javascript]\nx = \"file:../x\"", "is not a version"),
        ("[python]\ngreet = true", "needs a version"),
    ];
    for (index, (text, expected)) in cases.into_iter().enumerate() {
        let toml = format!("{}\n{text}\n", APP.1);
        let app = [("app/isimud.toml", &*toml), ("app/src/main.imud", "")];
        let dir = files(&format!("installs_checked{index}"), &app);
        let error = fails(&isimud_app(&dir, &["run"]));
        assert!(error.contains(expected), "{error}");
    }
}
