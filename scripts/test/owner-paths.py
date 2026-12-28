#!/usr/bin/env python3
"""Runs random functions with owners and loans that the compiler accepts, and looks for wrong uses of memory.

Writes functions that move, lend and change owners in branches, loops, `defer` and `try`. Each line that the
compiler refuses is taken out, until it accepts the rest, which is then often close to what it refuses. The
sanitizers of clang see whether that uses memory that was freed, frees it twice or never does. Takes the
numbers to start from; each gives other functions."""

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
FUNCTIONS, RUNS, ROUNDS = 30, 100, 40
START = """levelDefine: low
import std.memory
struct Node { value: i32, next: own *Node }
struct Pair { left: own *Node, right: own *Node }
var state: u32 = 1
var sum: i64 = 0
fn bool pick() { unsafe { state = (state * 75 + 74) % 65537; return state % 5 < 2 } }
fn void add(n: i32) { unsafe { sum += n as i64 } }
fn void fail() throws { if pick() { throw "no" } }
fn own *Node make(value: i32) { return memory.new(Node(value: value, next: null)) }
fn own *Node two(value: i32) { return memory.new(Node(value: value, next: make(value))) }
fn own *Node risky(node: own *Node) throws { fail(); return node }
fn own *Node same(node: own *Node) { return node }
fn void eat(node: own *Node) { if node != null { add(node.value) } }
fn void eat_all(nums: own []i32) { if len(nums) > 0 { add(nums[0]) } }
fn i32 look(node: ref *Node) { if node == null { return 0 }; return node.value }
fn void change(node: ref var *Node, next: own *Node) { if node != null { node.next = next } }
fn void both(node: ref var *Node, other: ref *Node) { if node != null { node.value = look(other) } }
fn void fill(to: ref var []i32, from: ref []i32) { if len(to) > 0 { to[0] = len(from) as i32 } }
""".splitlines()
OWNERS, READERS, LISTS = ["a", "b", "c", "p.left", "p.right"], ["r", "s"], ["nums", "more"]
SIMPLE = [
    "{o} = make(1)",
    "{o} = two(2)",
    "{o} = {v}",
    "{o} = same({v})",
    "{o} = risky({v})",
    "{o} = memory.take({q})",
    "eat({v})",
    "memory.free({o})",
    "if {o} != null {{ {o}.next = {v} }}",
    "if {o} != null {{ {o}.next = make({o}.value) }}",
    "if {o} != null {{ {v} = memory.take({o}.next) }}",
    "if {o} != null && {o}.next != null {{ {r} = {o}.next.next }}",
    "p = Pair(left: {v}, right: {w})",
    "q = p",
    "p = q",
    "{r} = {o}",
    "{r} = {r}.next",
    "{r} = {s}",
    "{r} = m",
    "m = {o}",
    "if m != null {{ m = m.next }}",
    "if m != null {{ {r} = m.next }}",
    "if m != null {{ m.next = {v} }}",
    "if m != null {{ m.value = look({r}) }}",
    "change(m, {v})",
    "change({o}, make(look({o})))",
    "both({o}, {q})",
    "both({o}, {r})",
    "both(m, {r})",
    "add(look({r}))",
    "add(look({r}))",
    "add(look({s}))",
    "add(look(m))",
    "add(look({o}))",
    "eat_all({n})",
    "{n} = memory.own::<i32>(3)",
    "{n} = memory.resize({n}, 5)",
    "{n} = memory.resize({k}, 1)",
    "{n} = {k}",
    "{n} = memory.take({k})",
    "x = {n}",
    "x = {n}[0..len({n}) / 2]",
    "x = y",
    "y = {n}",
    "if len(x) > 0 {{ add(x[0]) }}",
    "if len(y) > 0 {{ y[0] = 3 }}",
    "fill({n}, {k})",
    "fill({n}, x)",
    "fill(y, x)",
]


class Writer:
    """Writes a function. The lines of `simple` can be taken out alone."""

    def __init__(self, choose, name):
        self.choose = choose
        self.simple = set()
        self.scoped = 0
        self.lines = [
            f"fn void {name}(a0: own *Node, n0: own []i32) throws {{",
            "var a: own *Node = a0",
            "var b: own *Node = two(1)",
            "var c: own *Node = null",
            "var p: Pair = Pair(left: make(1), right: null)",
            "var q: Pair = Pair(left: null, right: two(2))",
            "var nums: own []i32 = n0",
            "var more: own []i32 = memory.own::<i32>(2)",
            "var r: ref *Node = null",
            "var s: ref *Node = null",
            "var m: ref var *Node = null",
            "var kept: [i32; 2] = [1, 2]",
            "var x: ref []i32 = &kept",
            "var other: [i32; 2] = [1, 2]",
            "var y: ref var []i32 = &other",
        ]
        self.block(0, False, False, [])
        self.lines.append("}")

    def add(self, line):
        self.simple.add(len(self.lines))
        self.lines.append(line)

    def statement(self, scoped):
        choose = self.choose
        owners = OWNERS + scoped * 2
        o = choose.choice(owners)
        v, w = (choose.choice(["a", "b", "c", "null"] + scoped) for _ in range(2))
        r, s = choose.sample(READERS, 2)
        n, k = choose.choice(LISTS), choose.choice(LISTS)
        text = choose.choice(SIMPLE)
        line = text.format(o=o, q=choose.choice(owners), v=v, w=w, r=r, s=s, n=n, k=k)
        if line == f"{r} = {r}.next":
            line = f"if {r} != null {{ {line} }}"
        self.add(line)

    def block(self, depth, in_loop, is_last, scoped):
        """`is_last` is for the blocks of `defer`, which nothing can leave."""
        scoped = list(scoped)
        for _ in range(self.choose.randint(2, 6)):
            kind = self.choose.random()
            if depth < 3 and kind < 0.10:
                self.lines.append("if pick() {")
                self.block(depth + 1, in_loop, is_last, scoped)
                self.lines.append("} else {")
                self.block(depth + 1, in_loop, is_last, scoped)
                self.lines.append("}")
            elif depth < 3 and kind < 0.17:
                head = ["while pick() {"] + [f"for n{len(self.lines)} in {all} {{" for all in ("0..2", "nums", "x")]
                self.lines.append(self.choose.choice(head))
                self.block(depth + 1, True, is_last, scoped)
                self.lines.append("}")
            elif depth < 3 and kind < 0.21:
                self.lines.append("defer {")
                self.block(3, False, True, scoped)
                self.lines.append("}")
            elif depth < 3 and kind < 0.26:
                self.lines.append("try {")
                self.block(depth + 1, in_loop, is_last, scoped)
                self.lines.append(f"}} catch e{len(self.lines)} {{")
                self.block(depth + 1, in_loop, is_last, scoped)
                self.lines.append("}")
            elif kind < 0.30 and not is_last:
                self.add("fail()")
            elif kind < 0.33 and not is_last:
                self.add("if pick() { return }")
            elif kind < 0.37 and in_loop:
                self.add(f"if pick() {{ {self.choose.choice(['break', 'continue'])} }}")
            elif kind < 0.42:
                self.scoped += 1
                scoped.append(f"t{self.scoped}")
                self.lines.append(f"var t{self.scoped}: own *Node = two(3)")
            else:
                self.statement(scoped)


def problems(folder, functions):
    """Checks the functions. Gives the lines with errors of each."""
    lines = list(START)
    firsts = []
    for function in functions:
        firsts.append(len(lines) + 1)
        lines += function.lines
    lines.append("fn main() {")
    lines.append(f"for i in 0..{RUNS} {{")
    for index, _ in enumerate(functions):
        lines.append(f"try {{ test{index}(two(i as i32), memory.own::<i32>(2)) }} catch e{index} {{ }}")
    lines += ["}", "unsafe { println(sum) }", "}"]
    Path(folder, "t.imud").write_text("\n".join(lines) + "\n")
    command = [Isimud, "check", "--json", "t.imud"]
    result = subprocess.run(command, cwd=folder, capture_output=True, text=True)
    found = [set() for _ in functions]
    for problem in map(json.loads, result.stdout.splitlines()):
        if problem["severity"] != "error":
            continue
        line = problem["line"]
        owner = max((i for i, first in enumerate(firsts) if first <= line), default=None)
        if owner is None or line - firsts[owner] >= len(functions[owner].lines):
            raise SystemExit(f"error: another problem: {problem}")
        found[owner].add(line - firsts[owner])
    if result.returncode not in (0, 1) or (result.returncode and not any(found)):
        raise SystemExit(f"error: `isimud check` fails\n{result.stderr}")
    return found


def accepted(seed, folder):
    """Functions that the compiler accepts, and how many lines it refused."""
    choose = random.Random(seed)
    functions = [Writer(choose, f"test{index}") for index in range(FUNCTIONS)]
    refused = 0
    for _ in range(ROUNDS):
        found = problems(folder, functions)
        if not any(found):
            return functions, refused
        for function, lines in zip(functions, found):
            # Without the first lines, some of the others can be right.
            for line in sorted(lines)[: 1 + len(lines) // 3]:
                refused += 1
                if line in function.simple:
                    function.lines[line] = ""
                elif function.lines[line].startswith("for "):
                    function.lines[line] = f"for n{line} in 0..2 {{"
                else:
                    function.simple = set()
                    function.lines = [function.lines[0], "}"]
                    break
    left = [(function, line) for function, lines in zip(functions, found) for line in lines]
    shown = "\n".join(function.lines[line] for function, line in left)
    raise SystemExit(f"error: seed {seed} still has errors after {ROUNDS} rounds:\n{shown}")


def run(folder):
    environment = dict(os.environ, ISIMUD_CLANG=str(ROOT / "scripts/clang-sanitized"))
    command = [Isimud, "run", "t.imud"]
    return subprocess.run(command, cwd=folder, capture_output=True, text=True, env=environment)


def compare(seed):
    with tempfile.TemporaryDirectory() as folder:
        functions, refused = accepted(seed, folder)
        result = run(folder)
        if result.returncode == 0 and not result.stderr:
            left = sum(1 for function in functions for line in function.simple if function.lines[line])
            return left, refused, None
        # The first function that fails alone tells the most.
        for index, function in enumerate(functions):
            function.lines[0] = function.lines[0].replace(f"test{index}(", "test0(")
            problems(folder, [function])
            alone = run(folder)
            if alone.returncode or alone.stderr:
                return 0, 0, f"seed {seed}:\n" + "\n".join(function.lines) + "\n" + alone.stderr[:3000]
        return 0, 0, f"seed {seed}, only with all functions:\n{result.stderr[:3000]}"


def main():
    seeds = [int(seed) for seed in sys.argv[1:]] or range(4)
    with ProcessPoolExecutor(min(4, os.cpu_count() or 1)) as pool:
        results = list(pool.map(compare, seeds))
    wrong = [text for _, _, text in results if text]
    if wrong:
        raise SystemExit(f"error: {len(wrong)} programs use memory wrongly\n{min(wrong, key=len)}")
    lines, refused = (sum(result[index] for result in results) for index in range(2))
    if lines < refused:
        raise SystemExit(f"error: only {lines} lines were accepted, and {refused} refused")
    print(f"{lines} lines use memory well, after {refused} were refused")


if __name__ == "__main__":
    main()
