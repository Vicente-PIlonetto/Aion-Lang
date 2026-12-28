"use strict";

const assert = require("assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { test } = require("node:test");
const { pathToFileURL } = require("url");
const { environmentFor, findCompiler, connect, convert, levelOf } = require("../compiler");
const { MESSAGES, languageFor, message } = require("../messages");

const EXE = process.platform === "win32" ? "isimud.exe" : "isimud";
const BUILT = path.join(__dirname, "../../../target/debug", EXE);

function folder(files = {}) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "isimud-vscode-"));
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
  fs.mkdirSync(path.join(home, ".isimud/bin"), { recursive: true });
  fs.writeFileSync(path.join(home, ".isimud/bin", EXE), "", { mode: 0o755 });
  assert.strictEqual(findCompiler("", { PATH: "" }, home), path.join(home, ".imud", "bin", EXE));
  assert.strictEqual(findCompiler(path.join(inPath, EXE), {}, home), path.join(inPath, EXE));
  assert.strictEqual(findCompiler(path.join(home, "missing"), env, home), null);
  assert.strictEqual(findCompiler("isimud", env, home), null);
});

/// Starts the language server, and collects what it tells without being asked.
function start(compiler, args, env) {
  const notices = [];
  const waiting = [];
  let ended;
  const end = new Promise((resolve) => (ended = resolve));
  const server = connect(compiler, {
    args,
    env,
    onNotice(method, params) {
      notices.push({ method, params });
      waiting.splice(0).forEach((check) => check());
    },
    onEnd: ended,
  });
  /// Waits for a notice that fits, which can have come already.
  const notice = (fits) =>
    new Promise((resolve) => {
      const check = () => {
        const found = notices.find(fits);
        found ? resolve(found) : waiting.push(check);
      };
      check();
    });
  return { server, notice, end };
}

const documentOf = (file, text) => ({
  textDocument: { uri: pathToFileURL(file).href, languageId: "isimud", version: 1, text },
});

test("talks to the language server", async () => {
  const directory = folder({ "lib.imud": "public fn twice(x: int): return x * 2\n" });
  const file = path.join(directory, "main.imud");
  const { server, notice, end } = start(BUILT);
  const { capabilities } = await server.request("initialize", { capabilities: {} }).result;
  assert.strictEqual(capabilities.hoverProvider, true);
  server.notify("initialized", {});
  const document = documentOf(file, "import lib\nx = 'é🦀' + lib.twice(1)\n");
  server.notify("textDocument/didOpen", document);
  const { params } = await notice(({ params }) => params.diagnostics.length > 0);
  assert.strictEqual(params.uri, document.textDocument.uri);
  assert.deepStrictEqual(params.diagnostics[0].range.start, { line: 1, character: 4 });
  const place = { ...document, position: { line: 1, character: 18 } };
  const found = await server.request("textDocument/hover", place).result;
  assert.match(found.contents.value, /fn twice\(x: int\) -> int/);

  // One that is cancelled has no answer, whether or not the server was faster.
  const cancelled = server.request("textDocument/hover", place);
  cancelled.cancel();
  assert.strictEqual(await cancelled.result, null);
  await assert.rejects(server.request("no/such", {}).result, /unknown method/);
  await server.stop();
  assert.strictEqual(await end, null);
});

test("the errors are in the language of the settings", async () => {
  const file = path.join(folder(), "main.imud");
  const { server, notice, end } = start(BUILT, ["lsp"], environmentFor("pt-BR", process.env));
  await server.request("initialize", { capabilities: {} }).result;
  server.notify("textDocument/didOpen", documentOf(file, "x = soma(1)\n"));
  const { params } = await notice(({ params }) => params.diagnostics.length > 0);
  assert.strictEqual(params.diagnostics[0].message, "função desconhecida `soma`");
  await server.stop();
  await end;
});

test("without a chosen language, the variable of the system stays", () => {
  const env = { PATH: "/bin", ISIMUD_LANGUAGE: "es" };
  assert.deepStrictEqual(environmentFor("auto", env), env);
  assert.deepStrictEqual(environmentFor("en", env), { PATH: "/bin", ISIMUD_LANGUAGE: "en" });
});

test("a compiler that has no server is an error", { skip: process.platform === "win32" }, async () => {
  const old = path.join(
    folder({ isimud: "#!/bin/sh\necho 'error: unknown command `lsp`' >&2\nexit 2\n" }),
    "isimud",
  );
  const { server, end } = start(old);
  await assert.rejects(server.request("initialize", {}).result, /unknown command/);
  assert.match((await end).message, /unknown command/);
});

test("a program that cannot start is an error", async () => {
  const { server, end } = start(path.join(folder(), "none"));
  await assert.rejects(server.request("initialize", {}).result);
  assert.ok((await end) instanceof Error);
  // Nothing more reaches it.
  await assert.rejects(server.request("shutdown", null).result);
  server.notify("exit", null);
  await server.stop();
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

test("speaks the language of the settings, or else of the editor", () => {
  assert.strictEqual(languageFor("auto", "pt-br"), "pt-BR");
  assert.strictEqual(languageFor("auto", "es"), "es-ES");
  assert.strictEqual(languageFor("auto", "de"), "en");
  assert.strictEqual(languageFor("en", "pt-br"), "en");
  assert.strictEqual(languageFor("pt-BR", "en"), "pt-BR");
  assert.match(message("pt-BR", "wrongPath", "/a$&b"), /em "\/a\$&b"/);
  const names = Object.keys(MESSAGES.en);
  for (const messages of Object.values(MESSAGES)) {
    assert.deepStrictEqual(Object.keys(messages), names);
  }
});

test("each text of package.json exists in each language", () => {
  const wanted = fs.readFileSync(path.join(__dirname, "../package.json"), "utf8").match(/(?<="%)[\w.]+(?=%")/g);
  for (const file of ["package.nls.json", "package.nls.pt-br.json", "package.nls.es.json"]) {
    const texts = JSON.parse(fs.readFileSync(path.join(__dirname, "..", file), "utf8"));
    assert.deepStrictEqual(Object.keys(texts).sort(), [...new Set(wanted)].sort(), file);
  }
});

test("writes a file at another level, or says why not", async () => {
  const file = path.join(folder({ "a.imud": "old" }), "a.imud");
  const made = await convert(BUILT, file, "for i in range(3): println(i)\n", "medium");
  assert.match(made, /^levelDefine: medium\n\nfn main\(\) \{\n {4}for i in 0\.\.3 \{ println\(i\) \}\n\}\n$/);
  assert.strictEqual(fs.readFileSync(file, "utf8"), "old");
  const low = "levelDefine: low\nfn main() { let p: *i32 = null; println(p == null); }\n";
  await assert.rejects(convert(BUILT, file, low, "high"), /pointers are only at the low level/);
});
