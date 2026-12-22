#!/usr/bin/env python3
"""Runs `aion` in terminals of several sizes, on Linux and macOS. Needs a debug build."""

import fcntl
import os
import pty
import re
import struct
import termios
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AION = ROOT / "target" / "debug" / "aion"
ART = ROOT / "assets" / "branding" / "terminal"


def show(columns, command="", **variables):
    """What `aion` writes to a terminal this wide."""
    env = {"PATH": os.environ["PATH"], "TERM": "xterm-256color", "LANG": "en_US.UTF-8", **variables}
    child, terminal = pty.fork()
    if child == 0:
        # Wait until the terminal has its size.
        os.read(0, 1)
        os.execve(AION, [str(AION), *command.split()], env)
    fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", 40, columns, 0, 0))
    os.write(terminal, b"\n")
    out = b""
    try:
        while part := os.read(terminal, 4096):
            out += part
    except OSError:  # How Linux tells that the other side has closed.
        pass
    if os.waitpid(child, 0)[1] != 0:
        raise SystemExit(f"error: `aion {command}` failed: {out}")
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
    print("The welcome screen is fine")


main()
