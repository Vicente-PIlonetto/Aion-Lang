"use strict";

const path = require("path");
const vscode = require("vscode");
const {
  findCompiler,
  check,
  complete,
  format,
  editorColumn,
  compilerColumn,
  levelOf,
} = require("./compiler");

const INSTALL_PAGE = "https://vicente-pilonetto.github.io/Aion-Lang/install.html";
/// How long to wait after the last key before checking, in milliseconds.
const DELAY = 300;

let diagnostics;
let warned = false;
/// By the address of each open file: its timer and its running check.
const pending = new Map();
/// By the address of each open file: the errors its last check found, by file.
const results = new Map();

function activate(context) {
  diagnostics = vscode.languages.createDiagnosticCollection("aion");
  const { workspace, window } = vscode;
  context.subscriptions.push(
    diagnostics,
    vscode.commands.registerCommand("aion.run", runFile),
    vscode.languages.registerCompletionItemProvider(
      { language: "aion", scheme: "file" },
      { provideCompletionItems },
      ".",
    ),
    vscode.languages.registerDocumentFormattingEditProvider(
      { language: "aion", scheme: "file" },
      { provideDocumentFormattingEdits },
    ),
    workspace.onDidOpenTextDocument((document) => schedule(document, 0)),
    workspace.onDidChangeTextDocument(({ document }) => {
      if (isAion(document)) {
        schedule(document, DELAY);
        // They may import what changed.
        importers(document).forEach((other) => schedule(other, DELAY));
      }
      if (window.activeTextEditor && window.activeTextEditor.document === document) {
        chooseComments(document);
      }
    }),
    // Other open files may import the one that was saved.
    workspace.onDidSaveTextDocument((document) => isAion(document) && checkAll()),
    workspace.onDidCloseTextDocument(forget),
    workspace.onDidChangeConfiguration((change) => {
      if (change.affectsConfiguration("aion.path")) {
        warned = false;
        checkAll();
      }
    }),
    window.onDidChangeActiveTextEditor((editor) => editor && chooseComments(editor.document)),
    { dispose: () => pending.forEach(stop) },
  );
  if (window.activeTextEditor) {
    chooseComments(window.activeTextEditor.document);
  }
  checkAll();
}

function isAion(document) {
  return document.languageId === "aion" && document.uri.scheme === "file";
}

function checkAll() {
  vscode.workspace.textDocuments.forEach((document) => schedule(document, 0));
}

/// The other open files that import something.
function importers(document) {
  return openFiles().filter((other) => other !== document && /\bimport\b/.test(other.getText()));
}

function openFiles() {
  return vscode.workspace.textDocuments.filter((document) => isAion(document) && !document.isClosed);
}

/// The path and text of each file with changes that are not on the disk.
function unsaved() {
  return openFiles()
    .filter((document) => document.isDirty)
    .map((document) => [document.fileName, document.getText()]);
}

function stop(entry) {
  clearTimeout(entry.timer);
  if (entry.running) {
    entry.running.cancel();
  }
}

function schedule(document, delay) {
  if (!isAion(document)) {
    return;
  }
  const key = document.uri.toString();
  if (pending.has(key)) {
    stop(pending.get(key));
  }
  const entry = {};
  entry.timer = setTimeout(() => runCheck(document, key, entry), delay);
  pending.set(key, entry);
}

async function runCheck(document, key, entry) {
  const compiler = compilerOrWarn();
  if (!compiler) {
    forget(document);
    return;
  }
  const text = document.getText();
  try {
    entry.running = check(compiler, document.fileName, text, unsaved());
    const errors = await entry.running.result;
    const byFile = errors && (await locate(document, key, text, errors));
    // A newer check may have started, or the file may be closed.
    if (byFile && pending.get(key) === entry) {
      pending.delete(key);
      const before = results.get(key) || new Map();
      results.set(key, byFile);
      new Set([...before.keys(), ...byFile.keys()]).forEach(publish);
    }
  } catch (error) {
    if (pending.get(key) !== entry) {
      return;
    }
    forget(document);
    warnOnce(`AION could not check this file: ${error.message}`);
  }
}

/// Turns the errors of the compiler into those of the editor, by file.
async function locate(document, key, text, errors) {
  const byFile = new Map([[key, []]]);
  for (const error of errors) {
    const uri = vscode.Uri.file(path.resolve(path.dirname(document.fileName), error.file));
    const target = uri.toString();
    const lines = target === key ? text.split("\n") : (await textOf(uri)).split("\n");
    const at = (line, column) =>
      new vscode.Position(line - 1, editorColumn(lines[line - 1] || "", column));
    const message = error.help ? `${error.message}\nhelp: ${error.help}` : error.message;
    const range = new vscode.Range(at(error.line, error.column), at(error.endLine, error.endColumn));
    const diagnostic = new vscode.Diagnostic(range, message, vscode.DiagnosticSeverity.Error);
    diagnostic.source = "aion";
    byFile.set(target, [...(byFile.get(target) || []), diagnostic]);
  }
  return byFile;
}

async function textOf(uri) {
  const open = openFiles().find((document) => document.uri.toString() === uri.toString());
  if (open) {
    return open.getText();
  }
  try {
    return Buffer.from(await vscode.workspace.fs.readFile(uri)).toString("utf8");
  } catch {
    return "";
  }
}

/// Shows the errors of a file. If it is open, its own check knows best. If not,
/// those found through a file that imports it are shown.
function publish(target) {
  const own = results.get(target);
  const found = own
    ? own.get(target)
    : [...results.values()].map((byFile) => byFile.get(target)).find((list) => list);
  diagnostics.set(vscode.Uri.parse(target), found || []);
}

function forget(document) {
  const key = document.uri.toString();
  if (pending.has(key)) {
    stop(pending.get(key));
    pending.delete(key);
  }
  const before = results.get(key);
  results.delete(key);
  if (before) {
    [...before.keys()].forEach(publish);
  }
}

function compilerOrWarn() {
  const configured = vscode.workspace.getConfiguration("aion").get("path");
  const compiler = findCompiler(configured);
  if (!compiler) {
    warnOnce(
      configured
        ? `There is no aion compiler at "${configured}". Check the setting aion.path.`
        : "The aion compiler was not found, so errors cannot be shown.",
    );
  }
  return compiler;
}

/// Asks the compiler what fits at a place. Errors stay quiet here, as checking shows them.
async function provideCompletionItems(document, position, token) {
  const compiler = compilerOrWarn();
  if (!compiler) {
    return [];
  }
  const line = document.lineAt(position.line).text;
  const running = complete(
    compiler,
    document.fileName,
    document.getText(),
    position.line + 1,
    compilerColumn(line, position.character),
    unsaved(),
  );
  const cancelling = token.onCancellationRequested(running.cancel);
  try {
    const next = line.slice(position.character).replace(/^[\p{L}\p{N}_]+/u, "");
    return ((await running.result) || []).map((found) => completionItem(found, next));
  } catch {
    return [];
  } finally {
    cancelling.dispose();
  }
}

/// Errors stay quiet here too: a file that has any stays as it is.
async function provideDocumentFormattingEdits(document, options, token) {
  const compiler = compilerOrWarn();
  if (!compiler) {
    return [];
  }
  const text = document.getText();
  const running = format(compiler, document.fileName, text);
  const cancelling = token.onCancellationRequested(running.cancel);
  try {
    const formatted = await running.result;
    if (formatted === null || formatted === text) {
      return [];
    }
    const whole = new vscode.Range(0, 0, document.lineCount, 0);
    return [vscode.TextEdit.replace(document.validateRange(whole), formatted)];
  } catch {
    return [];
  } finally {
    cancelling.dispose();
  }
}

/// `next` is the text after the word that is written.
function completionItem({ label, kind, detail, takesValues }, next) {
  const kinds = vscode.CompletionItemKind;
  const item = new vscode.CompletionItem(
    label,
    {
      variable: kinds.Variable,
      function: kinds.Function,
      method: kinds.Method,
      struct: kinds.Struct,
      enum: kinds.Enum,
      variant: kinds.EnumMember,
      field: kinds.Field,
      module: kinds.Module,
      type: kinds.Class,
      keyword: kinds.Keyword,
    }[kind],
  );
  item.detail = detail;
  // What the program declares comes before the words of the language.
  item.sortText = `${{ keyword: 2, type: 1 }[kind] || 0}${label}`;
  if (["function", "method"].includes(kind) && takesValues !== null && !next.startsWith("(")) {
    item.insertText = new vscode.SnippetString(takesValues ? `${label}($0)` : `${label}()$0`);
  }
  return item;
}

async function warnOnce(message) {
  if (warned) {
    return;
  }
  warned = true;
  if ((await vscode.window.showWarningMessage(message, "How to install")) === "How to install") {
    vscode.env.openExternal(vscode.Uri.parse(INSTALL_PAGE));
  }
}

/// Lets the shortcut for comments write those of the file's level.
function chooseComments(document) {
  if (!isAion(document)) {
    return;
  }
  const comments =
    levelOf(document.getText()) === "high"
      ? { lineComment: "#" }
      : { lineComment: "//", blockComment: ["/*", "*/"] };
  if (chooseComments.current !== comments.lineComment) {
    chooseComments.current = comments.lineComment;
    if (chooseComments.registered) {
      chooseComments.registered.dispose();
    }
    chooseComments.registered = vscode.languages.setLanguageConfiguration("aion", { comments });
  }
}

async function runFile() {
  const editor = vscode.window.activeTextEditor;
  if (!editor || !isAion(editor.document)) {
    return;
  }
  warned = false;
  const compiler = compilerOrWarn();
  if (!compiler || (editor.document.isDirty && !(await editor.document.save()))) {
    return;
  }
  const file = editor.document.fileName;
  const folder = vscode.workspace.getWorkspaceFolder(editor.document.uri);
  const options = { cwd: path.dirname(file) };
  const task = new vscode.Task(
    { type: "aion" },
    folder || vscode.TaskScope.Workspace,
    `run ${path.basename(file)}`,
    "aion",
    new vscode.ProcessExecution(compiler, ["run", file], options),
  );
  task.presentationOptions = { clear: true };
  if (!(await starts(task))) {
    // Without an open folder, VS Code fails to start the first task of a window unless it is for
    // the home folder. The next one works.
    await starts(task);
  }
}

/// Starts a task and tells whether its program started.
async function starts(task) {
  const watching = [];
  try {
    return await new Promise((resolve, reject) => {
      const watch = (event, result) =>
        watching.push(
          event((found) => found.execution.task.name === task.name && resolve(result(found))),
        );
      // One that failed to start has no process.
      watch(vscode.tasks.onDidStartTaskProcess, ({ processId }) => Boolean(processId));
      watch(vscode.tasks.onDidEndTask, () => false);
      vscode.tasks.executeTask(task).then(undefined, reject);
    });
  } finally {
    watching.forEach((watcher) => watcher.dispose());
  }
}

function deactivate() {
  pending.forEach(stop);
}

module.exports = { activate, deactivate };
