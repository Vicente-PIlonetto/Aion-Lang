#!/usr/bin/env python3
"""Compares what the compiler says about pointers with what random functions do.

Writes functions that use, free and copy pointers in branches, loops, `defer` and `try`, and runs each many
times in a model of its own, with a random choice at every condition. An error for a line that some run went
through correctly is a mistake of the compiler. Takes the numbers to start from; each gives other functions."""

import json
import os
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
Isimud = Path(os.environ.get("Isimud", ROOT / "target/debug/isimud")).resolve()
FUNCTIONS, RUNS = 120, 300
VARIABLES = "xyz"
START = """levelDefine: low
import std.memory
fn void show(p: *i32) {}
fn bool pick() { return true }
fn void fail(n: i32) throws { if n > 0 { throw "no" } }
""".splitlines()


class Writer:
    """Writes a function, and keeps it as nested tuples for the model."""

    def __init__(self, choose, name):
        self.choose = choose
        self.lines = [f"fn void {name}(a: *i32, b: *i32, c: *i32) throws {{"]
        for variable, parameter in zip(VARIABLES, "abc"):
            self.write(f"var {variable}: *i32 = {parameter}")
        self.write("unsafe {")
        self.body = self.block(0, False, False)
        self.write("}")
        self.write("}")

    def write(self, line):
        self.lines.append(line)
        return len(self.lines) - 1

    def simple(self):
        kinds = ["use", "free", "copy", "null", "new", "give"]
        kind = self.choose.choices(kinds, [5, 5, 3, 1, 1, 1])[0]
        one, other = self.choose.choice(VARIABLES), self.choose.choice(VARIABLES)
        line = {
            "use": f"{one}[0] = 1",
            "free": f"memory.free({one})",
            "copy": f"{one} = {other}",
            "null": f"{one} = null",
            "new": f"{one} = memory.resize(null as *i32, 1)",
            "give": f"show({one})",
        }[kind]
        return (kind, one, other, self.write(line))

    def block(self, depth, in_loop, is_last):
        """`is_last` is for the blocks of `defer`, which nothing can leave."""
        found = []
        for _ in range(self.choose.randint(1, 4)):
            kind = self.choose.random()
            if depth < 3 and kind < 0.17:
                self.write("if pick() {")
                then = self.block(depth + 1, in_loop, is_last)
                self.write("} else {")
                found.append(("if", then, self.block(depth + 1, in_loop, is_last)))
                self.write("}")
            elif depth < 3 and kind < 0.28:
                self.write("while pick() {")
                found.append(("while", self.block(depth + 1, True, is_last)))
                self.write("}")
            elif depth < 3 and kind < 0.36:
                self.write("defer {")
                found.append(("defer", self.block(3, False, True)))
                self.write("}")
            elif depth < 3 and kind < 0.44:
                self.write("try {")
                body = self.block(depth + 1, in_loop, is_last)
                self.write(f"}} catch e{len(self.lines)} {{")
                found.append(("try", body, self.block(depth + 1, in_loop, is_last)))
                self.write("}")
            elif kind < 0.52 and not is_last:
                self.write("fail(1)")
                found.append(("fail",))
            elif kind < 0.57 and not is_last:
                self.write("if pick() { return }")
                found.append(("return",))
            elif kind < 0.62 and in_loop:
                word = self.choose.choice(["break", "continue"])
                self.write(f"if pick() {{ {word} }}")
                found.append((word,))
            else:
                found.append(self.simple())
        return found


class Leave(Exception):
    """An error, `return`, `break` or `continue`."""


class Stop(Exception):
    """The program panicked, or runs for too long."""


class Run:
    """One run of a function. Notes for each line how often it was right, wrong, and wrong again."""

    def __init__(self, choose, seen):
        self.choose, self.seen = choose, seen
        self.leads_to = {name: place for place, name in enumerate(VARIABLES)}
        self.places = len(VARIABLES)
        self.freed, self.told = set(), set()
        self.left = 200

    def note(self, line, place):
        # Nothing is known about lines that only null pointers get to.
        if place is not None:
            kind = 0 if place not in self.freed else 2 if place in self.told else 1
            self.seen.setdefault(line, [0, 0, 0])[kind] += 1

    def block(self, statements):
        last, leaving = [], None
        try:
            for statement in statements:
                if statement[0] == "defer":
                    last.append(statement[1])
                else:
                    self.statement(statement)
        except Leave as error:
            leaving = error
        for block in reversed(last):
            self.block(block)
        if leaving:
            raise leaving

    def statement(self, statement):
        self.left -= 1
        if self.left < 0:
            raise Stop
        kind = statement[0]
        if kind == "if":
            self.block(statement[self.choose.randint(1, 2)])
        elif kind == "while":
            while self.choose.random() < 0.5:
                try:
                    self.block(statement[1])
                except Leave as leaving:
                    if leaving.args[0] == "break":
                        break
                    if leaving.args[0] != "continue":
                        raise
        elif kind == "try":
            try:
                self.block(statement[1])
            except Leave as leaving:
                if leaving.args[0] != "fail":
                    raise
                self.block(statement[2])
        elif kind in ("fail", "return", "break", "continue"):
            if self.choose.random() < 0.4:
                raise Leave(kind)
        else:
            self.simple(*statement)

    def simple(self, kind, one, other, line):
        place = self.leads_to[one]
        if kind == "copy":
            self.leads_to[one] = self.leads_to[other]
        elif kind == "null":
            self.leads_to[one] = None
        elif kind == "new":
            self.leads_to[one] = self.places
            self.places += 1
        else:
            self.note(line, place)
        if kind == "use":
            if place is None:
                raise Stop
            if place in self.freed:
                self.told.add(place)
        elif kind == "free" and place is not None:
            self.freed.add(place)
            self.told.discard(place)


def compare(seed):
    """Returns how many lines were compared, how many mistakes went unseen, and the wrong errors."""
    choose = random.Random(seed)
    written = [Writer(choose, f"test{index}") for index in range(FUNCTIONS)]
    lines = START + [line for writer in written for line in writer.lines] + ["fn main() {}"]
    with tempfile.TemporaryDirectory() as folder:
        Path(folder, "t.imud").write_text("\n".join(lines) + "\n")
        command = [Isimud, "check", "--json", "t.imud"]
        result = subprocess.run(command, cwd=folder, capture_output=True, text=True)
    said = {}
    for problem in map(json.loads, result.stdout.splitlines()):
        if "freed" not in problem["message"]:
            raise SystemExit(f"error: seed {seed} gives another problem: {problem}")
        said.setdefault(problem["line"], set()).add(problem["severity"])
    if not said:
        raise SystemExit(f"error: the compiler found nothing\n{result.stderr}")

    compared, unseen, wrong = 0, 0, []
    first = len(START) + 1
    for writer in written:
        seen = {}
        for _ in range(RUNS):
            try:
                Run(choose, seen).block(writer.body)
            except (Leave, Stop):
                pass
        for line, (right, mistakes, _) in seen.items():
            found = said.get(first + line, set())
            compared += 1
            unseen += bool(mistakes and not found)
            if right and "error" in found:
                wrong.append(f"seed {seed}, line {line} of:\n" + "\n".join(writer.lines))
        first += len(writer.lines)
    return compared, unseen, wrong


def main():
    seeds = [int(seed) for seed in sys.argv[1:]] or range(4)
    with ProcessPoolExecutor() as pool:
        results = list(pool.map(compare, seeds))
    compared = sum(result[0] for result in results)
    unseen = sum(result[1] for result in results)
    wrong = [text for result in results for text in result[2]]
    if wrong:
        raise SystemExit(f"error: {len(wrong)} errors for lines that can be right\n{min(wrong, key=len)}")
    # Those are of variables that lead to the same memory on some paths only.
    if unseen * 20 > compared:
        raise SystemExit(f"error: {unseen} mistakes of {compared} lines were not seen")
    print(f"{compared} lines are as the compiler says, but for {unseen} mistakes it did not see")


if __name__ == "__main__":
    main()
