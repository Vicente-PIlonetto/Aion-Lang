// Talks to the `isimud` compiler. Knows nothing about the editor, so that Node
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
  const name = process.platform === "win32" ? "isimud.exe" : "isimud";
  if (configured) {
    return path.isAbsolute(configured) && isProgram(configured) ? configured : null;
  }
  const folders = (env.PATH || env.Path || "").split(path.delimiter).filter(path.isAbsolute);
  folders.push(path.join(env.ISIMUD_HOME || path.join(home, ".isimud"), "bin"));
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

/// The variables for the compiler, which speaks the language chosen in the settings. With `auto`
/// it does as in a terminal.
function environmentFor(chosen, env) {
  return chosen === "auto" ? env : { ...env, ISIMUD_LANGUAGE: chosen };
}

/// Writes the text of a file at another level. Rejects with what the compiler says if it cannot.
function convert(compiler, file, text, level, env = process.env) {
  const args = ["convert", "--stdin", file, "--to", level];
  const child = spawn(compiler, args, { cwd: path.dirname(file), env, windowsHide: true });
  let made = "";
  let trouble = "";
  child.stdout.setEncoding("utf8").on("data", (data) => (made += data));
  child.stderr.setEncoding("utf8").on("data", (data) => (trouble += data));
  // It may end before it reads everything.
  child.stdin.on("error", () => {});
  child.stdin.end(text);
  return new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", (code) => {
      if (code === 0) {
        resolve(made);
      } else {
        reject(new Error(trouble.trim() || `isimud ended with code ${code}`));
      }
    });
  });
}

/// How long a server has to end by itself, in milliseconds.
const PATIENCE = 2000;

/// Starts the language server of the compiler. `onNotice(method, params)` gets what it tells
/// without being asked. `onEnd(error)` runs once it ends, with `null` if `stop` was called.
function connect(compiler, { args = ["lsp"], env = process.env, onNotice, onEnd }) {
  const child = spawn(compiler, args, { cwd: os.homedir(), env, windowsHide: true });
  /// By number: what waits for an answer.
  const waiting = new Map();
  let next = 0;
  let isStopping = false;
  let failure = null;
  let trouble = "";

  const end = new Promise((resolve) => {
    const finish = (error) => {
      if (failure) {
        return;
      }
      failure = error;
      waiting.forEach(({ reject }) => reject(error));
      waiting.clear();
      onEnd(isStopping ? null : error);
      resolve();
    };
    child.on("error", finish);
    child.on("close", (code) => {
      finish(new Error(trouble.trim() || `isimud ended with code ${code}`));
    });
  });
  // It may end before it reads everything.
  child.stdin.on("error", () => {});
  // Only the last of it can tell why the server ended.
  child.stderr.setEncoding("utf8").on("data", (data) => {
    trouble = (trouble + data).slice(-2000);
  });
  readMessages(child.stdout, ({ id, method, params, result, error }) => {
    if (method) {
      onNotice(method, params);
      return;
    }
    const request = waiting.get(id);
    waiting.delete(id);
    if (request && error) {
      request.reject(new Error(error.message));
    } else if (request) {
      request.resolve(result);
    }
  });

  function send(message) {
    if (!failure) {
      const content = JSON.stringify({ jsonrpc: "2.0", ...message });
      child.stdin.write(`Content-Length: ${Buffer.byteLength(content)}\r\n\r\n${content}`);
    }
  }

  /// `result` gives the answer, or `null` if `cancel` was called first.
  function request(method, params) {
    const id = ++next;
    const result = new Promise((resolve, reject) => {
      if (failure) {
        reject(failure);
      } else {
        waiting.set(id, { resolve, reject });
        send({ id, method, params });
      }
    });
    return {
      result,
      cancel() {
        const waits = waiting.get(id);
        if (waits) {
          waiting.delete(id);
          waits.resolve(null);
          send({ method: "$/cancelRequest", params: { id } });
        }
      },
    };
  }

  function notify(method, params) {
    send({ method, params });
  }

  /// Ends the server, and waits for that.
  async function stop() {
    isStopping = true;
    request("shutdown", null).result.catch(() => {});
    notify("exit", null);
    const timer = setTimeout(() => child.kill(), PATIENCE);
    await end;
    clearTimeout(timer);
  }

  return { request, notify, stop };
}

/// Gives each message of a stream, which has a header with its size in bytes.
function readMessages(stream, give) {
  let data = Buffer.alloc(0);
  stream.on("data", (more) => {
    data = Buffer.concat([data, more]);
    for (;;) {
      const start = data.indexOf("\r\n\r\n");
      if (start < 0) {
        return;
      }
      const size = Number(/^Content-Length: (\d+)/im.exec(data.toString("latin1", 0, start))?.[1]);
      const content = start + 4;
      // Without a size, there is no way to go on.
      if (!(data.length >= content + size)) {
        return;
      }
      const message = data.toString("utf8", content, content + size);
      data = data.subarray(content + size);
      give(JSON.parse(message));
    }
  });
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

module.exports = { environmentFor, findCompiler, connect, convert, levelOf };
