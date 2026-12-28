// Runs inside VS Code. README.md says how.
"use strict";

const assert = require("assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const vscode = require("vscode");

const EXE = process.platform === "win32" ? "isimud.exe" : "isimud";
const BUILT = path.join(__dirname, "../../../target/debug", EXE);

async function until(what, condition) {
  for (let tries = 0; tries < 100; tries++) {
    if (await condition()) {
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`waited too long for ${what}`);
}

const errorsOf = (uri) => vscode.languages.getDiagnostics(uri);

async function replace(editor, text) {
  const whole = new vscode.Range(0, 0, editor.document.lineCount, 0);
  assert.ok(await editor.edit((edit) => edit.replace(whole, text)));
}

async function run() {
  await vscode.workspace.getConfiguration("isimud").update("path", BUILT, true);
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "isimud-editor-"));
  const file = (name, text) => {
    fs.writeFileSync(path.join(directory, name), text);
    return vscode.Uri.file(path.join(directory, name));
  };
  const lib = file("lib.imud", "public fn one(): return 1\n");
  const main = file("main.imud", 'import lib\nx = "🦀" + lib.one()\n');

  let editor = await vscode.window.showTextDocument(main);
  assert.strictEqual(editor.document.languageId, "isimud");
  await until("the first error", () => errorsOf(main).length === 1);
  const { range, source } = errorsOf(main)[0];
  assert.strictEqual(source, "isimud");
  assert.deepStrictEqual([range.start.line, range.start.character], [1, 4]);
  assert.strictEqual(range.end.character, 'x = "🦀" + lib.one()'.length);

  assert.strictEqual(errorsOf(main)[0].severity, vscode.DiagnosticSeverity.Error);

  // A warning does not look like an error.
  await replace(
    editor,
    "levelDefine: low\nimport std.memory\nfn main() {\n    let p: *i32 = memory.alloc::<i32>(1)\n}\n",
  );
  await until("the warning", () => errorsOf(main)[0]?.severity === vscode.DiagnosticSeverity.Warning);

  // Text that is not saved is checked too.
  await replace(editor, "import lib\nprintln(lib.one())\n");
  await until("the error to go away", () => errorsOf(main).length === 0);

  // An error in a file that is not open shows there.
  file("lib.imud", "public fn one(): return missing\n");
  await editor.document.save();
  await until("the error of the import", () => errorsOf(lib).length === 1);
  file("lib.imud", "public fn one(): return 1\n");
  await replace(editor, "import lib\nprintln(lib.one() + 1)\n");
  await editor.document.save();
  await until("the import to be fixed", () => errorsOf(lib).length === 0);

  // A change that is not saved in one file counts for those that import it.
  const other = await vscode.window.showTextDocument(lib);
  await replace(other, "public fn uno(): return 1\n");
  await until("the error of the importer", () => errorsOf(main).length === 1);
  await replace(other, "public fn one(): return 1\n");
  await until("the importer to be right again", () => errorsOf(main).length === 0);
  await other.document.save();
  editor = await vscode.window.showTextDocument(main);

  // Formatting works on the text that is not saved.
  await replace(editor, "import lib\nif  true:\n  println( lib.one() )\n");
  const edits = await vscode.commands.executeCommand("vscode.executeFormatDocumentProvider", main, {
    tabSize: 2,
    insertSpaces: true,
  });
  const formatted = new vscode.WorkspaceEdit();
  formatted.set(main, edits);
  assert.ok(await vscode.workspace.applyEdit(formatted));
  const expected = "import lib\nif true:\n    println(lib.one())\n";
  assert.strictEqual(editor.document.getText(), expected);

  // Suggestions know the text that is not saved, and do not repeat what is written.
  const suggest = async (text, line, column) => {
    await replace(editor, text);
    const place = new vscode.Position(line, column);
    const command = "vscode.executeCompletionItemProvider";
    const { items } = await vscode.commands.executeCommand(command, main, place, ".");
    return items.filter((item) => item.kind !== vscode.CompletionItemKind.Text);
  };
  const [one, ...others] = await suggest('import lib\nx = "🦀" + lib.', 1, 15);
  assert.deepStrictEqual([one.label, one.insertText.value, others.length], ["one", "one()$0", 0]);
  const [called] = await suggest("import lib\nx = lib.o()", 1, 9);
  assert.strictEqual(called.insertText, "one");
  const names = await suggest("total = 1\nprint(t)", 1, 7);
  assert.strictEqual(names.find((item) => item.label === "total").detail, "int");

  // What the library has is imported when it is used.
  await replace(editor, "x = io.exists(1)\n");
  await until("the unknown module", () => errorsOf(main)[0]?.code === "unknown-module");
  const spot = new vscode.Range(0, 5, 0, 5);
  const fixes = await vscode.commands.executeCommand("vscode.executeCodeActionProvider", main, spot);
  const fix = fixes.find(({ title }) => title === "Add the import of `std.io`");
  assert.ok(await vscode.workspace.applyEdit(fix.edit));
  assert.strictEqual(editor.document.getText(), "import std.io\n\nx = io.exists(1)\n");
  const [added] = await suggest("x = io.", 0, 7);
  assert.strictEqual(added.additionalTextEdits[0].newText, "import std.io\n\n");

  // Lines find their place while they are typed. Typing for real needs a window with the focus.
  assert.ok(vscode.workspace.getConfiguration("editor", editor.document).get("formatOnType"));
  await replace(editor, "if true:\n    pass\n    else:\n");
  const moves = await vscode.commands.executeCommand(
    "vscode.executeFormatOnTypeProvider",
    main,
    new vscode.Position(2, 9),
    ":",
    { tabSize: 4, insertSpaces: true },
  );
  const moved = new vscode.WorkspaceEdit();
  moved.set(main, moves);
  assert.ok(await vscode.workspace.applyEdit(moved));
  assert.strictEqual(editor.document.getText(), "if true:\n    pass\nelse:\n");

  // What a name is, where it comes from and where else it is.
  await replace(editor, "import lib\nprintln(lib.one())\nlast = lib.one()\n");
  const place = new vscode.Position(1, 13);
  const ask = (command, ...rest) => vscode.commands.executeCommand(command, main, ...rest);
  const [hover] = await ask("vscode.executeHoverProvider", place);
  assert.match(hover.contents[0].value, /fn one\(\) -> int/);
  const [definition] = await ask("vscode.executeDefinitionProvider", place);
  assert.strictEqual(definition.uri.toString(), lib.toString());
  assert.deepStrictEqual([definition.range.start.line, definition.range.start.character], [0, 10]);
  const references = await ask("vscode.executeReferenceProvider", place);
  assert.strictEqual(references.length, 3);
  const symbols = await ask("vscode.executeDocumentSymbolProvider");
  assert.deepStrictEqual(symbols.map(({ name, kind }) => [name, kind]), [
    ["last", vscode.SymbolKind.Variable],
  ]);

  // Errors that can no longer be checked do not stay.
  await replace(editor, "println(missing)\n");
  await until("the new error", () => errorsOf(main).length === 1);
  const settings = vscode.workspace.getConfiguration("isimud");
  await settings.update("path", path.join(directory, "none"), true);
  await until("the old error to go away", () => errorsOf(main).length === 0);
  await settings.update("path", BUILT, true);
  await until("the error to return", () => errorsOf(main).length === 1);

  // The comments follow the level.
  const comment = async (text) => {
    await replace(editor, text);
    editor.selection = new vscode.Selection(1, 0, 1, 0);
    await new Promise((resolve) => setTimeout(resolve, 300));
    await vscode.commands.executeCommand("editor.action.commentLine");
    return editor.document.lineAt(1).text;
  };
  assert.strictEqual(await comment("levelDefine: low\nfn main() { }\n"), "// fn main() { }");
  assert.strictEqual(await comment("levelDefine: high\nprintln(1)\n"), "# println(1)");

  // Running a file starts it in its folder.
  await replace(editor, 'import std.io\nimport std.process\nif not io.exists("lib.imud"): process.exit(3)\n');
  const codes = [];
  vscode.tasks.onDidEndTaskProcess(({ exitCode }) => codes.push(exitCode));
  await vscode.commands.executeCommand("isimud.run");
  await until("the program to end", () => codes.some((code) => code !== undefined));
  assert.strictEqual(codes.at(-1), 0);
  console.log("The extension works.");
}

module.exports = { run };
