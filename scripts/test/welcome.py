#!/usr/bin/env python3
"""Runs `isimud` in terminals of several sizes, on Linux and macOS. Needs a debug build."""

import fcntl
import os
import pty
import re
import shutil
import struct
import subprocess
import tempfile
import termios
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ISIMUD = ROOT / "target" / "debug" / "isimud"
ART = ROOT / "assets" / "branding" / "terminal"


def show(columns, command="", isimud=ISIMUD, fails=False, **variables):
    """What `isimud` writes to a terminal this wide."""
    env = {"PATH": os.environ["PATH"], "TERM": "xterm-256color", "LANG": "en_US.UTF-8", **variables}
    child, terminal = pty.fork()
    if child == 0:
        # Wait until the terminal has its size.
        os.read(0, 1)
        os.execve(isimud, [str(isimud), *command.split()], env)
    fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", 40, columns, 0, 0))
    os.write(terminal, b"\n")
    out = b""
    try:
        while part := os.read(terminal, 4096):
            out += part
    except OSError:  # How Linux tells that the other side has closed.
        pass
    if (os.waitpid(child, 0)[1] != 0) != fails:
        raise SystemExit(f"error: `isimud {command}` {'worked' if fails else 'failed'}: {out}")
    return out.decode().replace("\r\n", "\n")


def check(name, text, art, has_colors, columns):
    plain = re.sub(r"\x1b\[[0-9;]*m", "", text)
    rows = (ART / f"{art}.txt").read_text(encoding="utf-8").splitlines()
    problems = [
        (not all(row in plain for row in rows), f"does not show {art}"),
        (("\x1b" in text) != has_colors, "has colors" if not has_colors else "has no colors"),
        ("\x1b" in plain, "has other control codes"),
        (max(map(len, plain.splitlines())) >= columns, "is too wide"),
        ("One language. Every level." not in plain, "has no slogan"),
    ]
    for is_wrong, what in problems:
        if is_wrong:
            raise SystemExit(f"error: {name} {what}:\n{text}")


CARGO = """#!/bin/sh
[ -n "$FAILS" ] && { echo "   Compiling a v1.0.0" >&2; echo "error: no space left" >&2; exit 1; }
[ "$CARGO_TERM_PROGRESS_WHEN" = always ] || exit 1
echo "    Updating git repository" >&2
sleep 0.3
for i in 1 2 3 4; do printf '    Building [=>  ] %s/4: isimud-parser, isimud-sema\\r' $i >&2; sleep 0.15; done
echo "    Finished release" >&2
"""


def screen(text):
    """What a terminal shows after all is written over."""
    lines, row, column = [""], 0, 0
    for part in re.findall(r"\x1b\[[0-9;]*[A-Za-z]|[\r\n]|[^\x1b\r\n]+", text):
        if part[0] == "\x1b":
            count = int(part[2:-1]) if part[-1] in "ABC" else 0
            row += {"A": -count, "B": count}.get(part[-1], 0)
            column += count if part[-1] == "C" else 0
        elif part == "\r":
            column = 0
        elif part == "\n":
            row, column = row + 1, 0
        else:
            line = lines[row].ljust(column)
            lines[row] = line[:column] + part + line[column + len(part):]
            column += len(part)
        lines += [""] * (row + 1 - len(lines))
    return "\n".join(line.rstrip() for line in lines)


def check_update():
    """Updates a copy with a cargo that only pretends to build."""
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        (folder / "bin").mkdir()
        (folder / "tools").mkdir()
        isimud = Path(shutil.copy(ISIMUD, folder / "bin" / "isimud"))
        (folder / ".crates.toml").write_text("")
        (folder / "tools" / "cargo").write_text(CARGO)
        (folder / "tools" / "cargo").chmod(0o755)
        git = ["git", "-c", "user.name=test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"]
        subprocess.run([*git, "init", "-q", "-b", "main", folder / "source"], check=True)
        subprocess.run([*git, "commit", "-q", "--allow-empty", "-m", "test"], cwd=folder / "source", check=True)
        commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=folder / "source", text=True)[:7]
        variables = {
            "isimud": isimud, "HOME": str(folder), "PATH": f"{folder}/tools:{os.environ['PATH']}",
            "CARGO_HOME": str(folder), "ISIMUD_UPDATE_REPOSITORY": f"file://{folder}/source",
        }
        for columns in (100, 40):
            out = show(columns, "update", **variables)
            out = re.sub(r"\x1b\[[0-9;]*m", "", out)
            rows = out.replace("\r", "\n").split("\n")
            if max(len(row) for row in rows if "http" not in row) >= columns:
                raise SystemExit(f"error: an update is too wide:\n{out}")
            seen = screen(out)
            if f"Updated isimud to {commit} in 0:0" not in seen or "√ Building" not in seen:
                raise SystemExit(f"error: an update does not tell its end:\n{seen}")
            if columns == 100 and not ("█░" in out and "/4" in out and "isimud-parser" in out):
                raise SystemExit(f"error: an update shows no progress:\n{out}")
        # The faces need to know the version before.
        listed = '"isimud-cli 0.9.0 (git+https://example.com#' + "ab12cd3" + "0" * 33 + ')" = ["isimud"]\n'
        for language in ("C.UTF-8", "C"):
            (folder / ".crates.toml").write_text(listed)
            out = show(100, "update", LC_ALL=language, **variables)
            seen = screen(out)
            full = "█" * 24 if language != "C" else "#" * 24
            middle = [row for row in seen.split("\n") if "ab12cd3  " in row and commit in row]
            if len(middle) != 1 or full not in middle[0] or "Building" not in seen or "Updated" not in seen:
                raise SystemExit(f"error: the faces of an update are wrong:\n{seen}")
        (folder / ".crates.toml").write_text("")
        ascii_only = show(100, "update", LC_ALL="C", NO_COLOR="1", **variables)
        if not ascii_only.isascii() or "\x1b" in ascii_only:
            raise SystemExit(f"error: an update is not plain:\n{ascii_only}")
        failed = screen(show(100, "update", fails=True, FAILS="1", **variables))
        if "error: no space left" not in failed or "Compiling" in failed:
            raise SystemExit(f"error: a failed update does not say why:\n{failed}")
        if not isimud.exists():
            raise SystemExit("error: a failed update must keep isimud")


def main():
    for command in ["", "about"]:
        check("a wide terminal", show(120, command), "full-blocks", True, 120)
        check("a normal terminal", show(80, command), "compact-blocks", True, 80)
        check("NO_COLOR", show(120, command, NO_COLOR="1"), "full-blocks", False, 120)
        check("a dumb terminal", show(80, command, TERM="dumb"), "compact-ascii", False, 80)
        check("another encoding", show(120, command, LC_ALL="C"), "full-ascii", True, 120)
    # The terminal knows its width better than a variable that may be old.
    check("an old COLUMNS", show(120, COLUMNS="80"), "full-blocks", True, 120)
    if show(80, "--version").count("\x1b"):
        raise SystemExit("error: the version has control codes")
    check_update()
    print("The welcome screen is fine")


main()
