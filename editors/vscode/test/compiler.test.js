"use strict";

const assert = require("assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { test } = require("node:test");
const {
  findCompiler,
  check,
  complete,
  format,
  editorColumn,
  compilerColumn,
  levelOf,
} = require("../compiler");

const EXE = process.platform === "win32" ? "aion.exe" : "aion";
const BUILT = path.join(__dirname, "../../../target/debug", EXE);

function folder(files = {}) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "aion-vscode-"));
  process.once("exit", () => fs.rmSync(directory, { recursive: true, force: true }));
  for (const [name, text] of Object.entries(files)) {
    fs.writeFileSync(path.join(directory, name), text, { mode: 0o755 });
  }
  return directory;
}

test("finds the compiler in PATH, then where the installer puts it", () => {
  const inPath = folder({ [EXE]: "" });
  const home = folder();
  const env = { PATH: ["relative", folder(), inPath].join(path.delimiter) };
  assert.strictEqual(findCompiler("", env, home), path.join(inPath, EXE));
  assert.strictEqual(findCompiler("", { PATH: "" }, home), null);
  fs.mkdirSync(path.join(home, ".aion/bin"), { recursive: true });
  fs.writeFileSync(path.join(home, ".aion/bin", EXE), "", { mode: 0o755 });
  assert.strictEqual(findCompiler("", { PATH: "" }, home), path.join(home, ".aion", "bin", EXE));
  assert.strictEqual(findCompiler(path.join(inPath, EXE), {}, home), path.join(inPath, EXE));
  assert.strictEqual(findCompiler(path.join(home, "missing"), env, home), null);
  assert.strictEqual(findCompiler("aion", env, home), null);
});

test("reports the errors of text that is not saved", async () => {
  const directory = folder({ "lib.aion": "public fn f(): return 1\n" });
  const file = path.join(directory, "main.aion");
  const errors = await check(BUILT, file, "import lib\nx = lib.f() + \"a\"\nprint(y)\n").result;
  assert.deepStrictEqual(errors.map((error) => [error.line, error.column]), [[2, 5], [3, 7]]);
  assert.strictEqual(errors[0].file, file);
  assert.deepStrictEqual(await check(BUILT, file, "fn helper(): pass\n").result, []);
});

test("sees the text of other open files", async () => {
  const directory = folder({ "lib.aion": "public fn old(): return 1\n" });
  const [file, lib] = ["main.aion", "lib.aion"].map((name) => path.join(directory, name));
  const main = "import lib\nprint(lib.new())\n";
  const open = [[lib, "public fn new(): return 'é🦀'\n"]];
  assert.strictEqual((await check(BUILT, file, main).result).length, 1);
  assert.deepStrictEqual(await check(BUILT, file, main, open).result, []);
  const found = await complete(BUILT, file, "import lib\nprint(lib.", 2, 11, open).result;
  assert.deepStrictEqual(found.map((item) => item.label), ["new"]);
});

test("works with a compiler that only takes one file", { skip: process.platform === "win32" }, async () => {
  const old = path.join(
    folder({
      aion: `#!/bin/sh
case "$*" in *--open-files*) echo 'error: unknown option \`--open-files\`' >&2; exit 2;; esac
exec "${BUILT}" "$@"
`,
    }),
    "aion",
  );
  const file = path.join(folder(), "main.aion");
  assert.strictEqual((await check(old, file, "print(y)\n", [[file + "x", ""]]).result).length, 1);
});

test("lists what fits at a place", async () => {
  const directory = folder({ "lib.aion": "public fn twice(x: int): return x * 2\n" });
  const file = path.join(directory, "main.aion");
  const found = await complete(BUILT, file, "import lib\nprint(lib.", 2, 11).result;
  assert.deepStrictEqual(found, [
    { label: "twice", kind: "function", detail: "fn twice(x: int) -> int", takesValues: true },
  ]);
  const stopped = complete(BUILT, file, "", 1, 1);
  stopped.cancel();
  assert.strictEqual(await stopped.result, null);
});

test("formats text that is not saved", async () => {
  const file = path.join(folder(), "main.aion");
  const text = "if  true:\n  println( 'é🦀' )\n";
  assert.strictEqual(await format(BUILT, file, text).result, "if true:\n    println('é🦀')\n");
  await assert.rejects(format(BUILT, file, "x = (").result, /expected/);
});

test("a check can be cancelled", async () => {
  const running = check(BUILT, path.join(folder(), "a.aion"), "x = 1\n");
  running.cancel();
  assert.strictEqual(await running.result, null);
});

test("a compiler that fails is an error", async () => {
  await assert.rejects(check(process.execPath, path.join(folder(), "a.aion"), "").result);
  await assert.rejects(check(path.join(folder(), "none"), __filename, "").result);
});

test("columns count what the editor counts", () => {
  assert.strictEqual(editorColumn('x = "é🦀" + 1', 1), 0);
  assert.strictEqual(editorColumn('x = "é🦀" + 1', 9), 9);
  assert.strictEqual(editorColumn("ab", 9), 2);
  assert.strictEqual(compilerColumn('x = "é🦀" + 1', 9), 9);
  assert.strictEqual(compilerColumn("ab", 0), 1);
});

test("knows the level of a file", () => {
  assert.strictEqual(levelOf(""), "high");
  assert.strictEqual(levelOf("x = 1\nlevelDefine: low"), "high");
  assert.strictEqual(levelOf("// a\n# b\n/* c\n*/ level_define: medium\n"), "medium");
  assert.strictEqual(levelOf("LevelDefine:<low>\n"), "low");
  assert.strictEqual(levelOf("defineLevel: low\n"), "low");
});

test("finds the level after any comments, in little time", () => {
  assert.strictEqual(levelOf("/* a /* b */ c */ // d\n\n#\nlevelDefine: low"), "low");
  assert.strictEqual(levelOf("/* levelDefine: low */"), "high");
  assert.strictEqual(levelOf("/* never closed"), "high");
  const start = Date.now();
  for (const text of ["#", "/*", "*//*", "/**/", "//", " ", "# \n"]) {
    levelOf(`/*${text.repeat(5000)}x`);
    levelOf(`${text.repeat(5000)}x`);
  }
  assert.ok(Date.now() - start < 2000);
});
