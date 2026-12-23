// Talks to the `aion` compiler. Knows nothing about the editor, so that Node
// alone can test it.
"use strict";

const { spawn } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");

/// Finds the compiler: the configured one, then in PATH, then where the installer
/// puts it. Editors started from a menu may not have the PATH of the terminal.
/// Always gives a full path, as some systems would also look in the current folder.
function findCompiler(configured, env = process.env, home = os.homedir()) {
  const name = process.platform === "win32" ? "aion.exe" : "aion";
  if (configured) {
    return path.isAbsolute(configured) && isProgram(configured) ? configured : null;
  }
  const folders = (env.PATH || env.Path || "").split(path.delimiter).filter(path.isAbsolute);
  folders.push(path.join(env.AION_HOME || path.join(home, ".aion"), "bin"));
  return folders.map((folder) => path.join(folder, name)).find(isProgram) || null;
}

function isProgram(file) {
  try {
    fs.accessSync(file, fs.constants.X_OK);
    return fs.statSync(file).isFile();
  } catch {
    return false;
  }
}

/// Starts checking a file whose text is `text`. `open` has the path and text of the other files
/// that are open, which it may import. `result` gives the errors found, or `null` if `cancel`
/// was called first.
function check(compiler, file, text, open = []) {
  return start(compiler, ["check", "--json", "--module", file], file, text, open);
}

/// Starts listing what could be written at a line and column, both as the compiler counts
/// them. `result` gives them, or `null` if `cancel` was called first.
function complete(compiler, file, text, line, column, open = []) {
  return start(compiler, ["complete", "--at", `${line}:${column}`, file], file, text, open);
}

/// Starts formatting the text of a file. `result` gives the new text, or `null` if `cancel` was
/// called first.
function format(compiler, file, text) {
  return launch(compiler, ["fmt", "--stdin"], file, text, (output) => output);
}

/// Runs the compiler with the open files. One from before 0.8 only takes the text of `file`.
function start(compiler, args, file, text, open) {
  const files = [[file, text], ...open.filter(([path]) => path !== file)];
  const input = files.map(([path, text]) => `${Buffer.byteLength(text)} ${path}\n${text}`).join("");
  let running = launch(compiler, [...args, "--open-files"], file, input);
  let cancelled = false;
  const result = running.result.catch((error) => {
    if (cancelled || !error.message.includes("unknown option `--open-files`")) {
      throw error;
    }
    running = launch(compiler, [...args, "--stdin"], file, text);
    return running.result;
  });
  return {
    result,
    cancel() {
      cancelled = true;
      running.cancel();
    },
  };
}

/// Runs the compiler, which prints a line of JSON for each thing it finds unless `read` says
/// otherwise.
function launch(compiler, args, file, text, read = parseLines) {
  const child = spawn(compiler, args, {
    cwd: path.dirname(file),
    windowsHide: true,
  });
  let cancelled = false;
  const result = new Promise((resolve, reject) => {
    let output = "";
    let trouble = "";
    child.stdout.setEncoding("utf8").on("data", (data) => (output += data));
    child.stderr.setEncoding("utf8").on("data", (data) => (trouble += data));
    // The compiler may end before it reads everything.
    child.stdin.on("error", () => {});
    child.on("error", reject);
    child.on("close", (code) => {
      if (cancelled) {
        resolve(null);
      } else if (code === 0 || (code === 1 && output)) {
        try {
          resolve(read(output));
        } catch (error) {
          reject(error);
        }
      } else {
        reject(new Error(trouble.trim() || `aion ended with code ${code}`));
      }
    });
    child.stdin.end(text);
  });
  return {
    result,
    cancel() {
      cancelled = true;
      child.kill();
    },
  };
}

function parseLines(output) {
  return output
    .split("\n")
    .filter((line) => line)
    .map((line) => JSON.parse(line));
}

/// Turns a column of the compiler, which counts characters from 1, into one of
/// the editor, which counts UTF-16 units from 0.
function editorColumn(line, column) {
  return Array.from(line).slice(0, column - 1).join("").length;
}

/// The opposite: a column of the compiler for one of the editor.
function compilerColumn(line, column) {
  return Array.from(line.slice(0, column)).length + 1;
}

/// The level a file declares. The compiler decides; this only picks the comments
/// that the editor writes.
function levelOf(text) {
  const declaration =
    /(?:levelDefine|level_define|LevelDefine|defineLevel|define_level|DefineLevel)[ \t]*:[ \t]*<?[ \t]*(\w+)/y;
  declaration.lastIndex = afterComments(text);
  const found = declaration.exec(text);
  return found && ["medium", "low"].includes(found[1]) ? found[1] : "high";
}

/// Where the first text that is neither space nor a comment starts.
function afterComments(text) {
  let at = 0;
  while (at < text.length) {
    if (/\s/.test(text[at])) {
      at++;
    } else if (text[at] === "#" || text.startsWith("//", at)) {
      const end = text.indexOf("\n", at);
      at = end < 0 ? text.length : end;
    } else if (text.startsWith("/*", at)) {
      // They can contain others.
      let depth = 0;
      do {
        if (text.startsWith("/*", at)) {
          depth++;
          at += 2;
        } else if (text.startsWith("*/", at)) {
          depth--;
          at += 2;
        } else {
          at++;
        }
      } while (depth > 0 && at < text.length);
    } else {
      break;
    }
  }
  return at;
}

module.exports = {
  findCompiler,
  check,
  complete,
  format,
  editorColumn,
  compilerColumn,
  levelOf,
};
