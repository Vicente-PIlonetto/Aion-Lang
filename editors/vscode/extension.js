"use strict";

const path = require("path");
const vscode = require("vscode");
const { environmentFor, findCompiler, connect, convert, levelOf } = require("./compiler");
const { languageFor, message } = require("./messages");

/// A server that ends sooner than this after it started, in milliseconds, is not started again.
const TOO_SOON = 10000;

let diagnostics;
let warned = false;
/// Where the reasons go for a file that cannot change its level.
let reasons = null;
/// The language server that runs, if any, with its `connection`.
let server = null;

function activate(context) {
  diagnostics = vscode.languages.createDiagnosticCollection("isimud");
  const { workspace, window, languages } = vscode;
  const files = { language: "isimud", scheme: "file" };
  context.subscriptions.push(
    diagnostics,
    vscode.commands.registerCommand("isimud.run", runFile),
    vscode.commands.registerCommand("isimud.convert", convertFile),
    languages.registerCompletionItemProvider(files, { provideCompletionItems }, "."),
    languages.registerHoverProvider(files, { provideHover }),
    languages.registerDefinitionProvider(files, { provideDefinition }),
    languages.registerReferenceProvider(files, { provideReferences }),
    languages.registerDocumentSymbolProvider(files, { provideDocumentSymbols }),
    languages.registerDocumentFormattingEditProvider(files, { provideDocumentFormattingEdits }),
    languages.registerOnTypeFormattingEditProvider(files, { provideOnTypeFormattingEdits }, ":", "\n"),
    languages.registerCodeActionsProvider(files, { provideCodeActions }),
    workspace.onDidOpenTextDocument(opened),
    workspace.onDidChangeTextDocument(({ document }) => {
      if (isIsimud(document)) {
        tell("didChange", {
          textDocument: { uri: document.uri.toString(), version: document.version },
          contentChanges: [{ text: document.getText() }],
        });
      }
      if (window.activeTextEditor && window.activeTextEditor.document === document) {
        chooseComments(document);
      }
    }),
    workspace.onDidSaveTextDocument((document) => isIsimud(document) && tell("didSave", about(document))),
    workspace.onDidCloseTextDocument((document) => isIsimud(document) && tell("didClose", about(document))),
    workspace.onDidChangeConfiguration((change) => {
      if (["isimud.path", "isimud.language"].some((name) => change.affectsConfiguration(name))) {
        warned = false;
        stop().then(openAll);
      }
    }),
    window.onDidChangeActiveTextEditor((editor) => editor && chooseComments(editor.document)),
  );
  if (window.activeTextEditor) {
    chooseComments(window.activeTextEditor.document);
  }
  openAll();
}

function isIsimud(document) {
  return document.languageId === "isimud" && document.uri.scheme === "file";
}

function openFiles() {
  return vscode.workspace.textDocuments.filter((document) => isIsimud(document) && !document.isClosed);
}

/// Starts the server if there is a file for it.
function openAll() {
  if (openFiles().length > 0) {
    startServer();
  }
}

function opened(document) {
  if (!isIsimud(document)) {
    return;
  }
  if (server) {
    tellOpened(document);
  } else {
    // It hears of all the open files when it starts.
    startServer();
  }
}

function tellOpened(document) {
  const { languageId, version } = document;
  const { textDocument } = about(document);
  tell("didOpen", { textDocument: { ...textDocument, languageId, version, text: document.getText() } });
}

/// How the server knows a file.
function about(document) {
  return { textDocument: { uri: document.uri.toString() } };
}

/// Tells the server what happened to a file.
function tell(event, params) {
  if (server) {
    server.connection.notify(`textDocument/${event}`, params);
  }
}

function startServer() {
  const compiler = compilerOrWarn();
  if (!compiler) {
    return;
  }
  const started = Date.now();
  const own = {};
  own.connection = connect(compiler, {
    env: environmentFor(chosenLanguage(), process.env),
    onNotice(method, params) {
      if (server === own && method === "textDocument/publishDiagnostics") {
        diagnostics.set(vscode.Uri.parse(params.uri), params.diagnostics.map(toDiagnostic));
      }
    },
    onEnd(error) {
      if (server !== own) {
        return;
      }
      server = null;
      diagnostics.clear();
      if (Date.now() - started > TOO_SOON) {
        openAll();
      } else if (error) {
        warnOnce(
          error.message.includes("unknown command `lsp`")
            ? say("tooOld")
            : say("ended", error.message),
        );
      }
    },
  });
  server = own;
  const { connection } = own;
  const capabilities = {
    textDocument: { completion: { completionItem: { snippetSupport: true } } },
  };
  // The server reads messages in order, so these need not wait for the answer.
  connection
    .request("initialize", { processId: process.pid, rootUri: null, capabilities })
    .result.catch(() => {});
  connection.notify("initialized", {});
  openFiles().forEach(tellOpened);
}

async function stop() {
  const old = server;
  server = null;
  diagnostics.clear();
  if (old) {
    await old.connection.stop();
  }
}

/// Asks the server about a file, and maybe a place in it. Trouble stays quiet, as the answer
/// is only missing then.
async function ask(method, document, token, params = {}) {
  if (!server) {
    return null;
  }
  const running = server.connection.request(`textDocument/${method}`, {
    ...about(document),
    ...params,
  });
  const cancelling = token.onCancellationRequested(running.cancel);
  try {
    return await running.result;
  } catch {
    return null;
  } finally {
    cancelling.dispose();
  }
}

const at = ({ line, character }) => ({ position: { line, character } });
const toRange = ({ start, end }) =>
  new vscode.Range(start.line, start.character, end.line, end.character);
const toLocation = ({ uri, range }) => new vscode.Location(vscode.Uri.parse(uri), toRange(range));

const toEdit = ({ range, newText }) => vscode.TextEdit.replace(toRange(range), newText);

function toDiagnostic({ range, message, severity, source, code }) {
  // The protocol counts these from 1, and the editor from 0.
  const diagnostic = new vscode.Diagnostic(toRange(range), message, severity - 1);
  diagnostic.source = source;
  diagnostic.code = code;
  return diagnostic;
}

async function provideCompletionItems(document, position, token) {
  const found = await ask("completion", document, token, at(position));
  return (found || []).map(({ label, kind, detail, sortText, insertText, additionalTextEdits }) => {
    // The protocol counts the kinds from 1, and the editor from 0.
    const item = new vscode.CompletionItem(label, kind - 1);
    item.detail = detail;
    item.sortText = sortText;
    if (insertText) {
      item.insertText = new vscode.SnippetString(insertText);
    }
    item.additionalTextEdits = additionalTextEdits?.map(toEdit);
    return item;
  });
}

async function provideHover(document, position, token) {
  const found = await ask("hover", document, token, at(position));
  return found && new vscode.Hover(new vscode.MarkdownString(found.contents.value), toRange(found.range));
}

async function provideDefinition(document, position, token) {
  const found = await ask("definition", document, token, at(position));
  return found && toLocation(found);
}

async function provideReferences(document, position, { includeDeclaration }, token) {
  const params = { ...at(position), context: { includeDeclaration } };
  return ((await ask("references", document, token, params)) || []).map(toLocation);
}

async function provideDocumentSymbols(document, token) {
  const toSymbol = ({ name, kind, range, selectionRange, children }) => {
    const [whole, own] = [range, selectionRange].map(toRange);
    // These count from 1 in the protocol too.
    const symbol = new vscode.DocumentSymbol(name, "", kind - 1, whole, own);
    symbol.children = children.map(toSymbol);
    return symbol;
  };
  return ((await ask("documentSymbol", document, token)) || []).map(toSymbol);
}

async function provideDocumentFormattingEdits(document, { tabSize, insertSpaces }, token) {
  const options = { options: { tabSize, insertSpaces } };
  const found = await ask("formatting", document, token, options);
  return (found || []).map(toEdit);
}

async function provideOnTypeFormattingEdits(document, position, ch, { tabSize, insertSpaces }, token) {
  const params = { ...at(position), ch, options: { tabSize, insertSpaces } };
  return ((await ask("onTypeFormatting", document, token, params)) || []).map(toEdit);
}

async function provideCodeActions(document, range, context, token) {
  const known = context.diagnostics.filter(({ source, code }) => source === "isimud" && code);
  if (known.length === 0) {
    return [];
  }
  const { start, end } = range;
  const errors = known.map(({ range: { start, end }, code, message, source }) => {
    return { range: { start, end }, code, message, source };
  });
  const params = { range: { start, end }, context: { diagnostics: errors } };
  return ((await ask("codeAction", document, token, params)) || []).map(({ title, edit }) => {
    const action = new vscode.CodeAction(title, vscode.CodeActionKind.QuickFix);
    action.diagnostics = known;
    action.isPreferred = true;
    action.edit = new vscode.WorkspaceEdit();
    for (const [uri, edits] of Object.entries(edit.changes)) {
      action.edit.set(vscode.Uri.parse(uri), edits.map(toEdit));
    }
    return action;
  });
}

function compilerOrWarn() {
  const configured = vscode.workspace.getConfiguration("isimud").get("path");
  const compiler = findCompiler(configured);
  if (!compiler) {
    warnOnce(
      configured
        ? say("wrongPath", configured)
        : say("noCompiler"),
    );
  }
  return compiler;
}

/// A message in the language of the settings, or of the editor.
function say(name, value) {
  return message(languageFor(chosenLanguage(), vscode.env.language), name, value);
}

function chosenLanguage() {
  return vscode.workspace.getConfiguration("isimud").get("language");
}

async function warnOnce(text) {
  if (warned) {
    return;
  }
  warned = true;
  const install = say("install");
  if ((await vscode.window.showWarningMessage(text, install)) === install) {
    vscode.env.openExternal(vscode.Uri.parse(say("installPage")));
  }
}

/// Lets the shortcut for comments write those of the file's level.
function chooseComments(document) {
  if (!isIsimud(document)) {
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
    chooseComments.registered = vscode.languages.setLanguageConfiguration("isimud", { comments });
  }
}

async function runFile() {
  const editor = vscode.window.activeTextEditor;
  if (!editor || !isIsimud(editor.document)) {
    return;
  }
  warned = false;
  const compiler = compilerOrWarn();
  if (!compiler || (editor.document.isDirty && !(await editor.document.save()))) {
    return;
  }
  const file = editor.document.fileName;
  const folder = vscode.workspace.getWorkspaceFolder(editor.document.uri);
  const env = environmentFor(chosenLanguage(), {});
  const options = { cwd: path.dirname(file), env };
  const task = new vscode.Task(
    { type: "isimud" },
    folder || vscode.TaskScope.Workspace,
    `run ${path.basename(file)}`,
    "isimud",
    new vscode.ProcessExecution(compiler, ["run", file], options),
  );
  task.presentationOptions = { clear: true };
  if (!(await starts(task))) {
    // Without an open folder, VS Code fails to start the first task of a window unless it is for
    // the home folder. The next one works.
    await starts(task);
  }
}

/// Asks for another level and writes the file at it, as a change that can be undone.
async function convertFile() {
  const editor = vscode.window.activeTextEditor;
  if (!editor || !isIsimud(editor.document)) {
    return;
  }
  warned = false;
  const compiler = compilerOrWarn();
  if (!compiler) {
    return;
  }
  const { document } = editor;
  const { version } = document;
  const text = document.getText();
  const levels = ["high", "medium", "low"].filter((level) => level !== levelOf(text));
  const choices = levels.map((level) => ({ label: level, description: say(level) }));
  const chosen = await vscode.window.showQuickPick(choices, { placeHolder: say("whichLevel") });
  if (!chosen) {
    return;
  }
  try {
    const env = environmentFor(chosenLanguage(), process.env);
    const made = await convert(compiler, document.fileName, text, chosen.label, env);
    if (document.version !== version) {
      return;
    }
    const edit = new vscode.WorkspaceEdit();
    const whole = new vscode.Range(document.positionAt(0), document.positionAt(text.length));
    edit.replace(document.uri, whole, made);
    await vscode.workspace.applyEdit(edit);
  } catch (error) {
    if (error.message.includes("unknown command `convert`")) {
      warnOnce(say("tooOld"));
      return;
    }
    reasons = reasons || vscode.window.createOutputChannel("Isimud");
    reasons.replace(error.message);
    const why = say("showWhy");
    const text = say("notConverted", path.basename(document.fileName));
    if ((await vscode.window.showWarningMessage(text, why)) === why) {
      reasons.show(true);
    }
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
  if (reasons) {
    reasons.dispose();
  }
  return stop();
}

module.exports = { activate, deactivate };
