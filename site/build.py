#!/usr/bin/env python3
"""Builds the documentation site into build/site. Needs only Python and a built compiler.

    cargo build && python3 site/build.py
    python3 -m http.server -d build/site

Every Isimud example is compiled and run, and the build fails if its result differs from
the `output` block after it. `--bless` rewrites those blocks instead; read the changes
before committing them.

The words after "```isimud" say what an example is:
  (nothing)     a program
  error         a program the compiler must reject
  panic         a program that must panic
  test          a file whose tests pass, and `failing` one with a test that fails
  file=NAME     one file of a program; the first is the main one. A block of another
                language, such as "```c" or "```toml", can be one too
  from=PATH     the program in a file of the repository. The block itself is empty. With `test`
                after it, its tests run, and not its `main`
  predict       a program whose result the reader has to guess
  solution      the answer to an exercise, hidden until the reader asks for it

A block "```hint" is hidden too.

A lesson is one file that makes a page for each level. A line such as `<!-- medium low -->`
says which levels the text after it is for, and `<!-- all -->` ends that.

A translation is in a folder of `site/content` with the same name, such as
`pt-BR/lists.md`. It starts with `<!-- english: ... -->`, which says what text in English
it was made from, and has the same headings, markers and blocks in the same order. An empty
block is the same as in English, and one with only lines such as `~ "Hello" => "Olá"` changes
that in it. `--bless` writes its output. Pages without a translation are shown in English, with a
note, and the build lists the translations that are behind. After you update one:

    python3 site/build.py --updated site/content/pt-BR/lists.md

In the other languages, a switch shows each example with the reserved words of that language.
That version is made here, compiled and run too. If it does not work, such as when a variable
has the name of a word of that language, the example has no switch and the build lists it.
"""

import hashlib
import html
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / "site" / "content"
ASSETS = ROOT / "site" / "assets"
OUT = ROOT / "build" / "site"
ISIMUD = ROOT / "target" / "debug" / "isimud"
REPOSITORY = "https://github.com/Vicente-PIlonetto/Isimud"
ADDRESS = "https://vicente-pilonetto.github.io/Isimud/"
# The site is at the root in English, and in a folder in each of the others.
LANGUAGES = {"en": "English", "pt-BR": "Português", "es-ES": "Español"}
# The pages that are documents of the project, whose links start from their folders.
DOCUMENTS = {"roadmap": "docs/roadmap.md", "changelog": "CHANGELOG.md",
             "branding": "assets/branding/BRANDING.md"}
ADRS = sorted((ROOT / "docs/decisions").glob("*.md"))

# The pages in reading order. Titles come from the files.
LEVELS = ["high", "medium", "low"]
LESSONS = ["first-program", "variables", "numbers", "strings", "functions", "control-flow", "constants",
           "lists", "maps", "tuples", "structs", "enums", "classes", "inheritance", "interfaces",
           "generics", "any", "reflection", "modules", "errors", "testing", "threads"]
DOCS = [
    ("Start here", ["install", "levels"]),
    ("Reference", ["packages", "other-languages", "command-line", "debugging", "editors", "grammar"]),
    ("The project", ["name", "branding", "roadmap", "changelog", "decisions"]),
]
# Activities, and programs to read.
PRACTICE = ["practice-basics", "practice-data", "practice-objects"]
# Files that hold a page for each level, with markers for what is not in all.
BY_LEVEL = [*LESSONS, "libraries", *PRACTICE, "examples"]
# Lessons about what the other levels do not have.
LOW_LESSONS = ["pointers", "arrays", "owners", "c-and-rust", "kernels"]
# Activities for this level alone.
LOW_PRACTICE = ["practice-memory"]
ONLY_LOW = LOW_LESSONS + LOW_PRACTICE
LIBRARIES = ["std-db", "std-env", "std-http", "std-io", "std-javascript", "std-math", "std-net", "std-os", "std-os-linux",
             "std-os-windows", "std-path", "std-process", "std-python", "std-random", "std-string", "std-time",
             "std-vytra"]
ONLY_LOW_LIBRARIES = ["std-memory"]
# The tabs at the top. Each has its own list of pages at the side.
TABS = {
    "docs": DOCS,
    "learn": [section for level in LEVELS for section in (
        ("Start here", [f"first-program-{level}"]),
        ("The language", [f"{name}-{level}" for name in
                          LESSONS[1:] + (LOW_LESSONS if level == "low" else [])]),
        ("Practice", [f"{name}-{level}" for name in
                      PRACTICE + (LOW_PRACTICE if level == "low" else []) + ["examples"]]),
        ("In short", [f"syntax-{level}"]))],
    "libraries": [section for level in LEVELS for section in (
        ("Start here", [f"libraries-{level}"]),
        ("Standard library", [f"{name}-{level}" for name in sorted(
            LIBRARIES + (ONLY_LOW_LIBRARIES if level == "low" else []))]))],
}


class Failure(Exception):
    pass


# ---- Languages ----


@cache
def words_of(language):
    """What the site itself says, by the text in English."""
    if language == "en":
        return {}
    return json.loads((CONTENT / language / "interface.json").read_text(encoding="utf-8"))


def t(text, language=None):
    language = language or LANGUAGE[-1]
    if language == "en":
        return text
    if text not in words_of(language):
        raise Failure(f"site/content/{language}/interface.json has no `{text}`")
    return words_of(language)[text]


def base():
    """The way from a page to the root of the site."""
    return "" if LANGUAGE[-1] == "en" else "../"


STAMP = re.compile(r"<!-- english: (\w+) -->\n+")


def fingerprint(text):
    return hashlib.sha256(text.encode()).hexdigest()[:12]


def shape(text):
    """What a translation has in common with the original."""
    outside = re.sub(FENCE, lambda block: f"```{block[1]}", text)
    lines = outside.splitlines()
    # Of a heading, only its level.
    return [line.split(" ")[0] if line.startswith("#") else line
            for line in lines if line.startswith(("```", "#", "<!--"))]


def fill(text, original):
    """Puts the blocks in English where a translation left them empty."""
    blocks = iter(FENCE.findall(original))

    def filled(block):
        info, code = next(blocks)
        if block[2] and not block[2].startswith("~ "):
            return block[0]
        for line in block[2].splitlines():
            old, arrow, new = line.removeprefix("~ ").partition(" => ")
            if not arrow or old not in code:
                raise Failure(f"`{line}` changes nothing in:\n{code}")
            code = code.replace(old, new)
        return f"```{info}\n{code}```"

    return FENCE.sub(filled, text)


def translation(path):
    """A translated file as it is shown, and whether the original changed since. `None` without
    one, or if the original changed too much to show it."""
    if not path.exists():
        return None
    text = path.read_text(encoding="utf-8")
    original = (CONTENT / path.name).read_text(encoding="utf-8")
    stamp = STAMP.match(text)
    where = path.relative_to(ROOT)
    if not stamp:
        raise Failure(f"{where} must start with `<!-- english: {fingerprint(original)} -->`")
    text = text[stamp.end():]
    is_behind = stamp[1] != fingerprint(original)
    if path.suffix != ".md":
        return text, is_behind
    if shape(text) != shape(original):
        if is_behind:
            return None
        ours, theirs = shape(text), shape(original)
        at = next((i for i, (a, b) in enumerate(zip(ours, theirs)) if a != b), min(len(ours), len(theirs)))
        raise Failure(f"{where} differs from the page in English: {ours[at:at + 3]} instead of {theirs[at:at + 3]}")
    return fill(text, original), is_behind


def mark_updated(names):
    for name in names:
        path = Path(name).resolve()
        original = (CONTENT / path.name).read_text(encoding="utf-8")
        text = STAMP.sub("", path.read_text(encoding="utf-8"), count=1)
        path.write_text(f"<!-- english: {fingerprint(original)} -->\n\n{text}", encoding="utf-8")


# ---- Examples ----


# Most programs are the same in each language, and run once.
@cache
def run_example(files, kind, typed, arguments):
    """Compiles and runs a program that reads `typed`. Returns what it prints."""
    with tempfile.TemporaryDirectory() as directory:
        for name, text in files:
            path = Path(directory) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        command = {"error": "check", "test": "test", "failing": "test"}.get(kind, "run")
        result = subprocess.run([ISIMUD, command, files[0][0], *arguments], cwd=directory, text=True,
                                encoding="utf-8", capture_output=True, timeout=60, input=typed,
                                env={**os.environ, "ISIMUD_LANGUAGE": ""})
    wanted = {"error": 1, "failing": 1, "panic": 101}.get(kind, 0)
    printed = result.stdout + result.stderr
    if result.returncode != wanted:
        raise Failure(f"expected exit code {wanted}, got {result.returncode}:\n{printed}")
    return printed.rstrip("\n")


MARKER = re.compile(r"^<!-- ([a-z ]+) -->\n+", re.M)


def text_for(level, text):
    """The parts of a lesson that are for a level."""
    # The text before the first marker, then each marker's levels and text.
    parts = MARKER.split(text)
    kept = [parts[0]]
    for levels, part in zip(parts[1::2], parts[2::2]):
        if unknown := set(levels.split()) - {"all", *LEVELS}:
            raise Failure(f"unknown level in a marker: {', '.join(sorted(unknown))}")
        if levels == "all" or level in levels.split():
            kept.append(part)
    return "".join(kept)


FENCE = re.compile(r"^```([^\n]*)\n(.*?)^```$", re.M | re.S)


# What `import language.` calls each language, and its column in the table of the compiler.
WORDS = {"pt-BR": ("portuguese", 1), "es-ES": ("spanish", 2)}
# The examples with the words of each language, and what they print, by the example in English.
OWN_CODE, OWN_OUTPUT, WITHOUT_OWN = {}, {}, set()


def in_own_words(code, language):
    """An example with the reserved words of a language, or `None` if it has none to change."""
    name, column = WORDS[language]
    words = {row[0]: row[column] for row in TRANSLATED}
    # After a dot it is a name, but not after the two of a range.
    word = rf"(?:(?<![.\w])|(?<=\.\.))(?:{'|'.join(words)})\b"
    start = "#" if not re.search(r"levelDefine: *(medium|low)", code) else "//"
    token = re.compile(rf'(?P<comment>{start}[^\n]*|/\*.*?\*/)|(?P<string>"(?:\\.|\{{[^{{}}\n]*\}}|[^"\\\n])*")'
                       rf"|(?P<word>{word})", re.S)
    count = 0

    def change(match):
        nonlocal count
        if match["comment"]:
            return match[0]
        if match["string"]:
            # Between braces there is code.
            return re.sub(r"\{[^{}\n]*\}", lambda part: re.sub(word, lambda m: words[m[0]], part[0]), match[0])
        if match[0] in ("and", "or", "not") and re.match(" *:", code[match.end():]):
            return match[0]
        count += 1
        return words[match[0]]

    changed = token.sub(change, code)
    if not count or re.search(r"^import +language\b", code, re.M):
        return None
    head, rest = re.match(r"((?:levelDefine[^\n]*\n+)?)(.*)", changed, re.S).groups()
    gap = "" if rest.startswith(words["import"] + " ") else "\n"
    return f"{head}import language.{name}\n{gap}{rest}"


def without_warnings(output):
    """What a program printed, without the warnings after it, which are in the language of its file."""
    return re.split(r"^(?:warning|aviso|advertencia): ", output, maxsplit=1, flags=re.M)[0]


def run_in_own_words(files, kind, typed, arguments, printed, language, where):
    changed = [(name, name.endswith(".izu") and in_own_words(code, language)) for name, code in files]
    if not any(code for _, code in changed):
        return
    changed = [(name, new or old) for (name, new), (_, old) in zip(changed, files)]
    problem = ""
    # Some depend on the system, so one failure alone does not count.
    for run in (run_example, run_example.__wrapped__):
        try:
            output = run(tuple(changed), kind, typed, arguments)
        except Failure as failure:
            problem = str(failure)
            continue
        if kind not in ("", "predict", "solution") or without_warnings(output) == without_warnings(printed):
            break
        problem = f"it prints something else:\n{output}"
    else:
        WITHOUT_OWN.add((language, where, problem))
        return
    for (_, old), (_, new) in zip(files, changed):
        if new != old:
            OWN_CODE[language, old.rstrip("\n")] = new.rstrip("\n")
    if output != printed:
        OWN_OUTPUT[language, files[-1][1].rstrip("\n"), printed] = output


def check_examples(path, bless, language="en"):
    """Runs the examples of a page and compares them with their output blocks."""
    text = path.read_text(encoding="utf-8")
    if language != "en":
        found = translation(CONTENT / language / path.name)
        if found:
            path, text = CONTENT / language / path.name, found[0]
    blocks = list(FENCE.finditer(text))
    changes = {}
    files = []
    for index, block in enumerate(blocks):
        info, code = block[1].split(), block[2]
        is_other = info[:1] != ["isimud"]
        if is_other and not (files and info[1:] and info[1].startswith("file=")):
            continue
        kind = info[1] if len(info) > 1 else ""
        following = blocks[index + 1] if index + 1 < len(blocks) else None
        if kind.startswith("file="):
            files.append((kind.removeprefix("file="), code))
            if following and re.match(r"\w+ file=", following[1]):
                continue
            if is_other:
                code = files[0][1]
        elif kind.startswith("from="):
            code = (ROOT / kind.removeprefix("from=")).read_text(encoding="utf-8")
            files = [("main.izu", code)]
            if info[2:] == ["test"]:
                kind = "test"
        elif kind in ("", "error", "panic", "test", "failing", "predict", "solution"):
            files = [("main.izu", code)]
        else:
            raise Failure(f"{path.name}: unknown kind of example `{kind}`")
        level = path.stem.rpartition("-")[2] if path.stem.startswith("std-") else None
        if path.stem in ONLY_LOW:
            level = "low"
        if path.stem in BY_LEVEL:
            markers = MARKER.findall(text, 0, block.start())
            level = markers[-1] if markers else "all"
            if level not in LEVELS:
                raise Failure(f"{path.name}: this example must be for a single level:\n{code}")
        written = re.match(r"levelDefine: (\w+)\n", code)
        # Pages about libraries write out the high level too.
        found = written[1] if written else "high"
        if level and found != level:
            raise Failure(f"{path.name}: this example must be at the {level} level:\n{code}")
        arguments = []
        if following and following[1] == "arguments":
            # The command that starts the program.
            arguments = shlex.split(following[2])[3:]
            index += 1
            following = blocks[index + 1] if index + 1 < len(blocks) else None
        typed = ""
        if following and following[1] == "input":
            typed = following[2]
            following = blocks[index + 2] if index + 2 < len(blocks) else None
        try:
            printed = run_example(tuple(files), kind, typed, tuple(arguments))
        except Failure as failure:
            raise Failure(f"{path.name}: {failure}\n---\n{code}") from None
        if language != "en":
            run_in_own_words(files, "" if "=" in kind else kind, typed, tuple(arguments),
                             printed, language, f"{path.relative_to(ROOT)}: {code.strip().splitlines()[-1]}")
        files = []
        has_output = following is not None and following[1] == "output"
        if not has_output:
            if printed:
                raise Failure(f"{path.name}: this example needs an output block:\n{code}")
        elif following[2].rstrip("\n") != printed:
            if not bless:
                raise Failure(f"{path.name}: the output changed to:\n{printed}\n---\n{code}")
            changes[blocks.index(following)] = printed + "\n"
    if changes:
        # In a translation, the blocks that are empty stay so.
        text = path.read_text(encoding="utf-8")
        for index, block in reversed(list(enumerate(FENCE.finditer(text)))):
            if index in changes:
                text = text[:block.start(2)] + changes[index] + text[block.end(2):]
        path.write_text(text, encoding="utf-8")


# ---- Highlighting ----

KEYWORDS = ("namespace import as public private fn struct class enum interface abstract protected const match let var return if else while loop for in "
            "break continue true false and or not elif pass try catch throw throws "
            "except raise finally null unsafe defer levelDefine async await").split()
# Words that are names elsewhere, and what comes after them as keywords.
KEYWORDS += [r"(?:own|ref)(?=[ ](?:[*\[]|var[ ]))"]
KEYWORDS += [r"lock(?=[ ]\w+[ ]in\b)", r"switch(?=[ ][\w\"'(])", r"case(?=[ ][-\w\"'])", r"default(?=:)", r"do(?=[ ]\{|:)"]
TYPES = "int uint i8 i16 i32 i64 u8 u16 u32 u64 i128 u128 float f32 f64 decimal bool char string void any list map".split()
ISIMUD_TOKEN = re.compile(
    r"(?P<comment>(?://|#)[^\n]*|/\*.*?\*/)"
    r"|(?P<string>(?:\bb)?\"(?:\\.|\{[^{}\n]*\}|[^\"\\\n])*\"|'(?:\\(?:u\{\w+\}|.)|[^'\\\n])')"
    r"|(?P<number>\b\d[\w]*(?:\.\d[\w]*)?)"
    rf"|(?P<keyword>\b(?:{'|'.join(KEYWORDS)})\b)"
    rf"|(?P<type>\b(?:{'|'.join(TYPES)}|[A-Z]\w*)\b)"
    r"|(?P<call>\b[a-z_]\w*(?=\())", re.S)
ISIMUD_HIGH_TOKEN = re.compile(ISIMUD_TOKEN.pattern.replace("(?://|#)", "#"), re.S)
# The reserved words of `import language.portuguese` and the like, from the table of the compiler.
TRANSLATED = re.findall(r'^    \["(.+?)", "(.+?)", "(.+?)"\],$',
                        (ROOT / "crates/isimud-lexer/src/language.rs").read_text(encoding="utf-8"), re.M)


def translated_token(token, code):
    chosen = re.search(r"^import +language *\. *(portuguese|spanish)\b(?! *\.)", code, re.M)
    if not chosen:
        return token
    column = 1 if chosen[1] == "portuguese" else 2
    words = sorted((row[column] for row in TRANSLATED), key=len, reverse=True)
    # After a dot, or before a colon if it is an operator, such a word is a name.
    names = {row[column] for row in TRANSLATED if row[0] in ("and", "or", "not")}
    words = [word + "(?! *:)" if word in names else word for word in words]
    return re.compile(token.pattern.replace("(?P<keyword>", rf"(?P<keyword>(?<!\.)\b(?:{'|'.join(words)})\b|", 1), re.S)


LLVM_TOKEN = re.compile(
    r"(?P<comment>;[^\n]*)|(?P<string>c?\"[^\"\n]*\")|(?P<type>\b(?:i\d+|ptr|void|double|label)\b)"
    r"|(?P<keyword>\b(?:define|internal|call|ret|br|alloca|store|load|extractvalue|icmp|"
    r"unreachable)\b)|(?P<number>\b\d+\b)")
ASM_TOKEN = re.compile(r"(?P<comment>#[^\n]*)|(?P<type>%\w+)|(?P<number>\$-?\w+)"
                       r"|(?P<keyword>(?<=\t)[a-z]\w*(?=\t|\n|$))")
SHELL_TOKEN = re.compile(r"(?P<comment>(?<=\s)#[^\n]*|^#[^\n]*)", re.M)


def highlight(code, language):
    token = {"isimud": ISIMUD_TOKEN, "llvm": LLVM_TOKEN, "asm": ASM_TOKEN,
             "bash": SHELL_TOKEN}.get(language)
    if token is None:
        return html.escape(code)
    is_high = language == "isimud" and not re.search(r"levelDefine: *(medium|low)", code)
    if is_high:
        token = ISIMUD_HIGH_TOKEN
    if language == "isimud":
        token = translated_token(token, code)
    out, end = [], 0
    for match in token.finditer(code):
        out.append(html.escape(code[end:match.start()]))
        out.append(f'<span class="{match.lastgroup}">{html.escape(match[0])}</span>')
        end = match.end()
    return "".join(out) + html.escape(code[end:])


def both(code, own, show):
    """Something in English and in the words of the language of the page, of which one is seen."""
    if own is None:
        return show(code)
    return f'<span class="in-english">{show(code)}</span><span class="in-own">{show(own)}</span>'


def words_switch():
    names = [("english", "English"), ("own", LANGUAGES[LANGUAGE[-1]])]
    buttons = "".join(f'<button type="button" data-words="{key}">{name}</button>' for key, name in names)
    return f'<div class="words" role="group" aria-label="{t("Reserved words of the examples")}">{buttons}</div>'


def code_block(info, code, before=""):
    """A block of code. `before` is the code before it, which an output comes from."""
    words = info.split()
    language = words[0] if words else ""
    code = code.rstrip("\n")
    kind = words[1] if len(words) > 1 else ""
    if language == "output":
        return (f'<pre class="output" tabindex="0" aria-label="{t("Output")}">'
                f"{both(code, OWN_OUTPUT.get((LANGUAGE[-1], before, code)), html.escape)}</pre>")
    if language == "arguments":
        return (f'<div class="typed"><div class="file">{t("Started with")}</div>'
                f'<pre tabindex="0">{html.escape(code)}</pre></div>')
    if language == "input":
        return (f'<div class="typed"><div class="file">{t("Typed")}</div>'
                f'<pre tabindex="0">{html.escape(code)}</pre></div>')
    name = html.escape(kind[5:]) if kind.startswith("file=") else ""
    if kind.startswith("from="):
        path = kind.split()[0].removeprefix("from=")
        code = (ROOT / path).read_text(encoding="utf-8").rstrip("\n")
        name = f'<a href="{REPOSITORY}/blob/main/{path}">{html.escape(path)}</a>'
    if language == "hint":
        return f'<details class="hint"><summary>{t("Hint")}</summary><p>{inline(code)}</p></details>'
    own = OWN_CODE.get((LANGUAGE[-1], code)) if language == "isimud" else None
    bar = name + (words_switch() if own else "")
    return (f'<div class="code vytra-surface">{bar and f'<div class="file">{bar}</div>'}<pre tabindex="0"><code>'
            f"{both(code, own, lambda text: highlight(text, language))}</code></pre></div>")


def activity(kind, program, following):
    """An exercise: what it prints and a solution, or a program and a question about it."""
    given = "".join(code_block(info, code) for info, code in following if info != "output")
    output = next((code for info, code in following if info == "output"), "").rstrip("\n")
    shown = code_block("output", output, program.rstrip("\n"))
    if kind == "solution":
        return (f'{given}<p class="wanted">{t("It should print:")}</p>{shown}<details class="solution">'
                f'<summary>{t("Show a solution")}</summary>{code_block("isimud", program)}</details>')
    rows = output.count("\n") + 1
    return (f'{code_block("isimud", program)}{given}<form class="predict" hidden>'
            f'<label>{t("What does it print?")}<textarea class="vytra-input" rows="{rows}" spellcheck="false" '
            'autocapitalize="off" autocomplete="off"></textarea></label>'
            f'<button class="vytra-btn">{t("Check")}</button><p role="status"></p></form>'
            f'<details class="answer"><summary>{t("Show the answer")}</summary>{shown}</details>')


# ---- Markdown ----
# The part of Markdown these documents use. Anything else is an error or plain text.


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"<[^>]*>|&\w+;", "", text).lower()).strip("-")


def with_original_ids(content, headings, original):
    """Gives the headings of a translation the addresses of the original, so that a link to a
    section works in every language, and so does what the reader marked as done."""
    ids = []
    markdown(original, ids)
    names = iter([name for level, name, _ in ids if level > 1])
    content = re.sub(r'<(h[2-6]) id="[^"]*"><a href="[^"]*">',
                     lambda m: '<{0} id="{1}"><a href="#{1}">'.format(m[1], next(names)), content)
    return content, [(level, name, title) for (_, name, _), (level, _, title) in zip(ids, headings)]


def level_of(name):
    """The level that a page is about, or `None`."""
    subject, _, level = name.rpartition("-")
    return level if subject in {*BY_LEVEL, *ONLY_LOW, *LIBRARIES, *ONLY_LOW_LIBRARIES, "syntax"} else None


def link_target(target):
    """Turns links between files of the repository into links between pages. A link to a
    page with levels stays at the level of the page it is on."""
    if re.match(r"https?://|#", target):
        return target
    name, _, anchor = target.partition("#")
    stem = Path(name).stem
    if name.endswith(".md"):
        if stem not in PAGES:
            at_level = f"{stem}-{level_of(CURRENT[-1]) or 'high'}"
            stem = next((n for n in (at_level, f"{stem}-low") if n in PAGES), stem)
        if stem in PAGES:
            folder = "" if stem in PAGES_HERE else base()
            return f"{folder}{stem}.html" + (f"#{anchor}" if anchor else "")
        if stem.lower() in PAGES:
            return f"{stem.lower()}.html"
    page = CURRENT[-1] if CURRENT else ""
    file = (ROOT / DOCUMENTS.get(page, "README.md")).parent.joinpath(name).resolve()
    if not file.is_relative_to(ROOT) or not file.exists():
        raise Failure(f"broken link: {target}")
    return f"{REPOSITORY}/{'tree' if file.is_dir() else 'blob'}/main/{file.relative_to(ROOT).as_posix()}"


def inline(text):
    # Code comes first, as nothing inside it is markup.
    codes = []

    def keep(match):
        codes.append(f"<code>{html.escape(match[2].strip() if match[1] != '`' else match[2])}</code>")
        return f"\0{len(codes) - 1}\0"

    text = re.sub(r"(`+)(.+?)(?<!`)\1(?!`)", keep, text)
    text = html.escape(text.replace("\\|", "|"), quote=False)
    text = re.sub(r"\[([^\]]+)\]\(((?:[^()\s]|\([^()\s]*\))+)\)",
                  lambda m: f'<a href="{html.escape(link_target(m[2]))}">{m[1]}</a>', text)
    text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"(?<![\w*])\*(?=\S)([^*]+?)(?<=\S)\*(?![\w*])", r"<em>\1</em>", text)
    return re.sub("\0(\\d+)\0", lambda m: codes[int(m[1])], text)


# An image on its own line. The title is the caption.
IMAGE = re.compile(r'!\[([^\]]*)\]\((\S+\.jpg) "(.*)"\)')


def jpeg_size(path):
    """Browsers use the size to reserve the space before the image arrives."""
    data = path.read_bytes()
    at = 2
    while at < len(data):
        marker, length = data[at + 1], int.from_bytes(data[at + 2:at + 4], "big")
        if 0xC0 <= marker <= 0xC3:
            return (int.from_bytes(data[at + 7:at + 9], "big"),
                    int.from_bytes(data[at + 5:at + 7], "big"))
        at += 2 + length
    raise Failure(f"{path.name} is not a JPEG image")


ITEM = re.compile(r"^(\s*)(-|\d+\.) (.*)$")


def markdown(text, headings):
    """Converts a document. Adds (level, id, title) to `headings`."""
    lines = text.split("\n")
    out = []
    before = ""
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("```"):
            end = lines.index("```", i + 1)
            info, code = line[3:], "\n".join(lines[i + 1:end])
            i = end + 1
            kind = info.removeprefix("isimud ")
            if kind not in ("predict", "solution"):
                out.append(code_block(info, code, before))
                if info.startswith("isimud from="):
                    before = (ROOT / info.split()[1].removeprefix("from=")).read_text(encoding="utf-8").rstrip("\n")
                elif info not in ("output", "input", "arguments"):
                    before = code.rstrip("\n")
                continue
            following = []
            while i + 1 < len(lines) and lines[i + 1] in ("```input", "```output"):
                end = lines.index("```", i + 2)
                following.append((lines[i + 1][3:], "\n".join(lines[i + 2:end])))
                i = end + 1
            out.append(activity(kind, code, following))
        elif line.startswith("    "):
            start = i
            while i < len(lines) and (lines[i].startswith("    ") or not lines[i].strip()):
                i += 1
            out.append(code_block("", "\n".join(l[4:] for l in lines[start:i])))
        elif match := re.match(r"(#+) (.*)", line):
            level, title = len(match[1]), inline(match[2])
            name = slug(title)
            headings.append((level, name, re.sub(r"<[^>]*>", "", title)))
            out.append(f"<h1>{title}</h1>" if level == 1 else
                       f'<h{level} id="{name}"><a href="#{name}">{title}</a></h{level}>')
            i += 1
        elif match := IMAGE.fullmatch(line):
            width, height = jpeg_size(ASSETS / match[2])
            out.append(f'<figure><img src="{base()}{match[2]}" alt="{html.escape(match[1])}" '
                       f'width="{width}" height="{height}">'
                       f"<figcaption>{inline(match[3])}</figcaption></figure>")
            i += 1
        elif line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                cells = [cell.replace("\\|", "|") for cell in re.split(r"(?<!\\)\|", lines[i].strip()[1:-1])]
                rows.append([inline(cell.strip()) for cell in cells])
                i += 1
            head = "".join(f'<th scope="col">{cell}</th>' for cell in rows[0])
            body = "".join("<tr>" + "".join(f"<td>{cell}</td>" for cell in row) + "</tr>"
                           for row in rows[2:])
            out.append(f'<div class="table" tabindex="0"><table><thead><tr>{head}</tr></thead>'
                       f"<tbody>{body}</tbody></table></div>")
        elif match := ITEM.match(line):
            tag = "ul" if match[2] == "-" else "ol"
            indent = len(match[1])
            items = []
            while i < len(lines):
                match = ITEM.match(lines[i])
                if match and len(match[1]) == indent:
                    items.append([match[3]])
                elif lines[i].startswith(" " * (indent + 2)) and lines[i].strip():
                    items[-1].append(lines[i][indent + 2:])
                else:
                    break
                i += 1
            # An item is text, possibly followed by a list.
            out.append(f"<{tag}>" + "".join(f"<li>{list_item(item)}</li>" for item in items)
                       + f"</{tag}>")
        else:
            start = i
            while i < len(lines) and lines[i].strip() and not re.match(r"```|#+ |\|", lines[i]) \
                    and not (i > start and ITEM.match(lines[i])):
                i += 1
            out.append(f"<p>{inline(' '.join(l.strip() for l in lines[start:i]))}</p>")
    return "\n".join(out)


def list_item(lines):
    split = next((i for i, line in enumerate(lines) if i and ITEM.match(line)), len(lines))
    text = inline(" ".join(line.strip() for line in lines[:split]))
    return text + (markdown("\n".join(lines[split:]), []) if split < len(lines) else "")


# ---- Pages ----


def grammar_page():
    text = (ROOT / "docs/grammar/isimud.ebnf").read_text(encoding="utf-8")
    about = t("The complete syntax in EBNF, for people who write tools. For everyone else, [Levels](levels.md) "
              "and the syntax pages after it are easier to read.")
    return f"# {t('Grammar')}\n\n{about}\n\n```\n{text}```\n"


def decisions_page():
    entries = "".join(f"- [{title_of(path.read_text(encoding='utf-8'))}]({path.stem}.md)\n"
                      for path in ADRS)
    about = t("Each page records one decision, why it was made and what follows from it.")
    return f"# {t('Design decisions')}\n\n{about}\n\n{entries}"


def title_of(text):
    return re.match(r"# (.*)", text)[1].replace("`", "")


def source_of(name):
    """The Markdown of a page in English and its file."""
    lesson, _, level = name.rpartition("-")
    if name in DOCUMENTS:
        return (ROOT / DOCUMENTS[name]).read_text(encoding="utf-8"), DOCUMENTS[name]
    if lesson in {*BY_LEVEL, *ONLY_LOW}:
        text = (CONTENT / f"{lesson}.md").read_text(encoding="utf-8")
        return text_for(level, text), f"site/content/{lesson}.md"
    return (CONTENT / f"{name}.md").read_text(encoding="utf-8"), f"site/content/{name}.md"


class Page:
    """A page in the language of the site being built. `original` is its text in English, if it
    was translated, and `note` is about a translation that is missing or behind."""

    def __init__(self, text, source, language, original=None, note=None):
        self.text, self.source, self.language = text, source, language
        self.original, self.note = original, note


def sources():
    language = LANGUAGE[-1]
    pages = {}
    for name in (name for tab in TABS for name in names_of(tab)):
        if name == "grammar":
            pages[name] = Page(grammar_page(), "docs/grammar/isimud.ebnf", language)
            continue
        if name == "decisions":
            pages[name] = Page(decisions_page(), None, language)
            continue
        text, source = source_of(name)
        if language == "en":
            pages[name] = Page(text, source, "en")
            continue
        lesson, _, level = name.rpartition("-")
        file = f"{lesson}.md" if lesson in {*BY_LEVEL, *ONLY_LOW} else f"{name}.md"
        found = translation(CONTENT / language / file) if name not in DOCUMENTS else None
        if found is None:
            pages[name] = Page(text, source, "en", note=t("This page has not been translated yet."))
            continue
        translated, is_behind = found
        if lesson in {*BY_LEVEL, *ONLY_LOW}:
            translated = text_for(level, translated)
        note = t("The page in English is newer than this translation.") if is_behind else None
        pages[name] = Page(translated, f"site/content/{language}/{file}", language, text, note)
    if language == "en":
        for path in ADRS:
            pages[path.stem] = Page(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT)), "en")
    return pages


def logo():
    """The emblem without its color, which follows the theme."""
    text = (ROOT / "assets/branding/svg/isimud-symbol-minimal.svg").read_text(encoding="utf-8")
    text = text.replace('fill="#8BBCEA"', 'fill="currentColor"')
    return text.replace('role="img" aria-label="Isimud"', 'width="28" height="28" aria-hidden="true"')


LOGO = logo()


def names_of(tab):
    return [name for _, names in TABS[tab] for name in names]


def nearby(name):
    """The sections of the tab of a page, only with the pages of its level."""
    level = level_of(name)
    return [(section, names) for section, names in TABS[tab_of(name)]
            if all(level_of(other) in (None, level) for other in names)]


def short_title(name):
    """The title of a page where its level is known."""
    language = PAGES[name].language
    title = TITLES[name].removesuffix(at_level(name, language)).removeprefix(t("Practice: ", language))
    return title if title.startswith("std.") else title[0].upper() + title[1:]


def at_level(name, language):
    level = level_of(name)
    return t(f" at the {level} level", language) if level else ""


def tab_of(name):
    """The tab a page is in. Decisions are not listed and belong to the docs."""
    return next((tab for tab in TABS if name in names_of(tab)), "docs")


def layout(title, description, body, kind, tab="", level="", name="index"):
    template = (ROOT / "site" / "template.html").read_text(encoding="utf-8")
    values = {"title": html.escape(title), "description": html.escape(description, quote=True),
              "logo": LOGO, "repository": REPOSITORY, "body": body, "kind": kind,
              "tabs": tabs(tab), "level": level, "base": base(), "language": LANGUAGE[-1],
              "languages": language_links(name), "alternates": alternates(name), "words": words_for_script()}
    template = re.sub(r"\{\{_ (.+?)\}\}", lambda m: html.escape(t(m[1])), template)
    return re.sub(r"\{\{(\w+)\}\}", lambda m: values[m[1]], template)


def folder_of(language):
    return "" if language == "en" else f"{language}/"


def exists_in(name, language):
    """Decisions are only in English."""
    return language == "en" or not name[:4].isdigit()


def language_links(name):
    links = []
    for language, title in LANGUAGES.items():
        state = ' aria-current="true"' if language == LANGUAGE[-1] else ""
        page = name if exists_in(name, language) else "decisions"
        links.append(f'<a class="vytra-list__item" href="{base()}{folder_of(language)}{page}.html" '
                     f'lang="{language}" hreflang="{language}"{state}>{title}</a>')
    return "".join(links)


def alternates(name):
    """Tells search engines where the same page is in each language."""
    if name[:4].isdigit():
        return ""
    page = "" if name == "index" else f"{name}.html"
    links = [(language, folder_of(language)) for language in LANGUAGES] + [("x-default", "")]
    return "\n".join(f'<link rel="alternate" hreflang="{language}" href="{ADDRESS}{folder}{page}">'
                     for language, folder in links)


def words_for_script():
    """What site.js says, for the pages that are not in English."""
    texts = re.findall(r'\bt\("((?:[^"\\]|\\.)*)"', (ASSETS / "site.js").read_text(encoding="utf-8"))
    if LANGUAGE[-1] == "en":
        return ""
    texts = [json.loads(f'"{text}"') for text in texts]
    words = json.dumps({text: t(text) for text in texts}, ensure_ascii=False).replace("<", "\\u003c")
    return f'<script type="application/json" id="words">{words}</script>\n'


def tabs(current):
    links = []
    for tab in TABS:
        state = ' aria-current="page"' if tab == current else ""
        links.append(f'<a class="vytra-nav__link" href="{names_of(tab)[0]}.html"{state}>{t(tab.capitalize())}</a>')
    return "\n    ".join(links)


def full_title(name):
    """The title of a page where nothing around it tells its level."""
    title = TITLES[name]
    if name.rpartition("-")[0] in {*BY_LEVEL, *ONLY_LOW}:
        return title + at_level(name, PAGES[name].language)
    return title


def level_switch(name):
    """Links to the same page at the other levels."""
    level = level_of(name)
    if not level:
        return ""
    subject = name.rpartition("-")[0]
    links = []
    for other in LEVELS:
        state = ' aria-current="page"' if other == level else ""
        # What only one level has leads to the first page of the others.
        page = f"{subject}-{other}"
        first = "libraries" if subject.startswith("std-") else LESSONS[0]
        page = page if page in PAGES else f"{first}-{other}"
        links.append(f'<a href="{page}.html"{state}>{t(other.capitalize())}</a>')
    return f'<div class="levels" role="group" aria-label="{t('Level of this page')}">{"".join(links)}</div>'


def navigation(current):
    out = []
    for section, names in nearby(current):
        links = []
        for name in names:
            here = name == current or (name == "decisions" and current[:4].isdigit())
            state = ' aria-current="page"' if here else ""
            links.append(f'<li><a class="vytra-sidebar__item" href="{name}.html"{state}>'
                         f"{html.escape(short_title(name))}</a></li>")
        out.append(f'<h2 class="vytra-sidebar__label">{t(section)}</h2><ul>{"".join(links)}</ul>')
    return "".join(out)


def page(name, document):
    headings = []
    CURRENT.append(name)
    source = document.source
    content = markdown(document.text, headings)
    if document.original:
        content, headings = with_original_ids(content, headings, document.original)
    order = [other for _, names in nearby(name) for other in names]
    if name not in order:
        order = [path.stem for path in ADRS]
    at = order.index(name)
    turns = []
    for label, index in (("Previous", at - 1), ("Next", at + 1)):
        if 0 <= index < len(order):
            other = order[index]
            turns.append(f'<a class="{label.lower()} vytra-surface vytra-card vytra-card--interactive" '
                         f'href="{other}.html"><span>{t(label)}</span>{html.escape(short_title(other))}</a>')
    edit = (f'<p class="edit"><a href="{REPOSITORY}/blob/main/{source}">'
            f"{t('View the source of this page')}</a></p>" if source else "")
    contents = [h for h in headings if h[0] == 2]
    aside = ""
    if len(contents) > 1:
        links = "".join(f'<li><a href="#{i}">{t}</a></li>' for _, i, t in contents)
        aside = f'<nav class="contents" aria-label="{t('On this page')}"><h2>{t('On this page')}</h2><ul>{links}</ul></nav>'
    note = f'<p class="note" role="note">{document.note}</p>' if document.note else ""
    language = f' lang="{document.language}"' if document.language != LANGUAGE[-1] else ""
    body = (f'<div class="docs"><nav class="pages vytra-surface vytra-sidebar" aria-label="{t('Documentation')}">'
            f"{level_switch(name)}<details><summary>{t('All pages')}</summary>{navigation(name)}</details></nav>"
            f'<main id="main">{note}<article{language}>{content}</article>{edit}'
            f'<nav class="turns" aria-label="{t("Nearby pages")}">{"".join(turns)}</nav></main>{aside}</div>')
    first = re.search(r"<p>(.*?)</p>", content, re.S)
    description = re.sub(r"<[^>]*>", "", first[1]) if first else TITLES[name]
    return layout(f"{full_title(name)} | Isimud", html.unescape(description), body, "inner",
                  tab_of(name), level_of(name) or "", name), headings, content


def search_entries(name, content):
    """One entry for a page and one for each section of it."""
    entries = []
    for part in re.split(r"(?=<h[23] id=)", content):
        heading = re.match(r'<h[23] id="([^"]*)"><a[^>]*>(.*?)</a>', part)
        text = html.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]*>", " ", part))).strip()
        title = html.unescape(re.sub(r"<[^>]*>", "", heading[2])) if heading else TITLES[name]
        entries.append({"url": f"{name}.html" + (f"#{heading[1]}" if heading else ""),
                        "title": title, "page": full_title(name), "level": level_of(name),
                        "text": text})
    return entries


HOME_PROGRAM = """\
println(area(6, 7))

fn area(width: int, height: int):
    return width * height
"""


@cache
def home_code():
    """One function as Isimud, LLVM IR and assembly."""
    with tempfile.TemporaryDirectory() as directory:
        source, module = Path(directory) / "area.izu", Path(directory) / "area.ll"
        source.write_text(HOME_PROGRAM, encoding="utf-8")
        ir = subprocess.run([ISIMUD, "build", "area.izu", "--emit-llvm"], cwd=directory, check=True,
                            capture_output=True, text=True).stdout
        module.write_text(ir, encoding="utf-8")
        assembly = subprocess.run(["clang", "-Wno-override-module", "-S", "-o", "-", module],
                                  check=True, capture_output=True, text=True).stdout
    function = HOME_PROGRAM[HOME_PROGRAM.index("fn area"):]
    ir = re.search(r'^define[^\n]*@"isimud\.area".*?^\}', ir, re.M | re.S)[0]
    start = re.search(r'^"?_?isimud\.area"?:.*\n', assembly, re.M)
    lines = assembly[start.end():].split("\n")
    end = next(i for i, line in enumerate(lines) if re.match(r"\S*func_end|\s*\.size", line))
    # Directives describe the file, not what runs.
    lines = [line for line in lines[:end] if not re.match(r"\s*(\.(?!LBB)|#)", line)]
    assembly = "isimud.area:\n" + "\n".join(line.split("#")[0].rstrip() for line in lines)
    return (("isimud", function, "isimud"), ("llvm", ir, "llvm"), ("asm", assembly, "asm"))


def home():
    language = LANGUAGE[-1]
    text = (CONTENT / "home.html").read_text(encoding="utf-8")
    if language != "en":
        text, is_behind = translation(CONTENT / language / "home.html")
        if is_behind:
            BEHIND.append(f"site/content/{language}/home.html")
    for name, code, kind in home_code():
        text = text.replace(f"{{{{{name}}}}}", highlight(code.strip("\n"), kind))
    return layout(t("Isimud, a compiled language for every level"),
                  t("Isimud is a compiled, general-purpose language meant to reach from "
                    "applications down to kernels."), text.replace("{{base}}", base()), "home")


def check_all_shown():
    """Every example of the repository is on the page about them, which also runs it."""
    shown = set(re.findall(r"^```isimud from=(\S+)(?: test)?$", (CONTENT / "examples.md").read_text(encoding="utf-8"), re.M))
    for folder in ("examples", "examples/high", "examples/medium", "examples/low"):
        for path in (ROOT / folder).glob("*.izu"):
            if f"{folder}/{path.name}" not in shown:
                raise Failure(f"{folder}/{path.name} is not in site/content/examples.md")


def build_site():
    """Builds the pages in a language. Returns the addresses in them."""
    language = LANGUAGE[-1]
    folder = OUT / folder_of(language)
    folder.mkdir(exist_ok=True)
    pages = sources()
    PAGES_HERE.clear()
    PAGES_HERE.update(pages)
    PAGES.update(pages)
    TITLES.update({name: title_of(document.text) for name, document in pages.items()})
    ids, search = {}, []
    for name, document in pages.items():
        try:
            built, headings, content = page(name, document)
        except Failure as failure:
            raise Failure(f"{name}: {failure}") from None
        (folder / f"{name}.html").write_text(built, encoding="utf-8")
        ids[name] = {i for _, i, _ in headings}
        search += search_entries(name, content)
        if language != "en" and document.note:
            if document.original:
                BEHIND.append(document.source)
            else:
                MISSING.append((language, document.source))
    CURRENT.append("index")
    (folder / "index.html").write_text(home(), encoding="utf-8")
    ids["index"] = set()
    (folder / "search.json").write_text(json.dumps(search, ensure_ascii=False), encoding="utf-8")
    return ids


def not_found():
    """One page for every language, as it has one address."""
    texts = []
    for language in LANGUAGES:
        LANGUAGE.append(language)
        tag = "h1" if language == "en" else "h2"
        link = f'<a href="/Isimud/{folder_of(language)}install.html">{t("Install")}</a>'
        texts.append(f'<div lang="{language}"><{tag}>{t("This page does not exist")}</{tag}>'
                     f'<p>{t("It may have moved. Search above, or start from {link}.").format(link=link)}</p></div>')
        LANGUAGE.pop()
    return layout("Page not found | Isimud", "This page does not exist.",
                  f'<main id="main" class="missing">{"".join(texts)}</main>',
                  "inner").replace("<head>", '<head><base href="/Isimud/">')


def check_links(ids):
    for language in LANGUAGES:
        folder = folder_of(language)
        for file in (OUT / folder).glob("*.html"):
            text = file.read_text(encoding="utf-8")
            for target, anchor in re.findall(r'href="((?:\.\./)?(?:[a-zA-Z-]+/)?[a-z0-9-]+)\.html(?:#([^"]*))?"', text):
                path = (Path("/") / folder / target).as_posix()
                # `..` leads to the root, where English is.
                path = path.split("../")[-1] if "../" in path else path.lstrip("/")
                other, _, stem = path.rpartition("/")
                known = ids.get(other or "en", {})
                if stem not in known or anchor and anchor not in known[stem]:
                    raise Failure(f"{folder}{file.name}: broken link to {target}.html#{anchor}")


def main():
    if "--updated" in sys.argv[1:]:
        return mark_updated(sys.argv[sys.argv.index("--updated") + 1:])
    bless = "--bless" in sys.argv[1:]
    if not ISIMUD.exists():
        raise Failure("build the compiler first, with `cargo build`")
    check_all_shown()
    with ThreadPoolExecutor() as pool:
        list(pool.map(lambda path: check_examples(path, bless), sorted(CONTENT.glob("*.md"))))
        # After those in English, whose programs most of these share.
        others = [(path, language) for language in WORDS for path in sorted(CONTENT.glob("*.md"))]
        list(pool.map(lambda other: check_examples(other[0], bless, other[1]), others))

    shutil.rmtree(OUT, ignore_errors=True)
    shutil.copytree(ASSETS, OUT)
    ids = {}
    for language in LANGUAGES:
        LANGUAGE.append(language)
        ids[language] = build_site()
        LANGUAGE.pop()
    (OUT / "404.html").write_text(not_found(), encoding="utf-8")

    # These pages had these addresses before there was one for each level.
    for name in BY_LEVEL:
        target = f"{name}-high.html"
        title = title_of(source_of(f"{name}-high")[0])
        (OUT / f"{name}.html").write_text(
            f'<!doctype html><html lang="en"><meta charset="utf-8"><title>{title} | Isimud</title>'
            f'<link rel="canonical" href="{target}"><script>location.replace("{target}" + location.hash)</script>'
            f'<meta http-equiv="refresh" content="1; url={target}"><a href="{target}">This page has moved</a>',
            encoding="utf-8")
    check_links(ids)
    for language in LANGUAGES:
        if files := {file for other, file in MISSING if other == language}:
            print(f"Files without a translation in {language}: {len(files)}")
    for language, where, reason in sorted(WITHOUT_OWN):
        details = f"\n{reason}" if "--reasons" in sys.argv[1:] else ""
        print(f"Without the words of {language}: {where}{details}")
    if BEHIND:
        print(f"Behind the page in English: {', '.join(sorted(set(BEHIND)))}")
    print(f"Built {sum(map(len, ids.values())) + 1} pages in {OUT.relative_to(ROOT)}")


PAGES, TITLES = {}, {}
# The pages in the folder of the language being built. The others are only in English.
PAGES_HERE = {}
# The page and the language being built are the last ones.
CURRENT, LANGUAGE = ["index"], ["en"]
MISSING, BEHIND = [], []

if __name__ == "__main__":
    try:
        main()
    except Failure as failure:
        sys.exit(f"error: {failure}")
