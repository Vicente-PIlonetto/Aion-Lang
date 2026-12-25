#!/usr/bin/env python3
"""Builds the documentation site into build/site. Needs only Python and a built compiler.

    cargo build && python3 site/build.py
    python3 -m http.server -d build/site

Every AION example is compiled and run, and the build fails if its result differs from
the `output` block after it. `--bless` rewrites those blocks instead; read the changes
before committing them.

The words after "```aion" say what an example is:
  (nothing)     a program
  error         a program the compiler must reject
  panic         a program that must panic
  test          a file whose tests pass, and `failing` one with a test that fails
  file=NAME     one file of a program; the first is the main one. A block of another
                language, such as "```c" or "```toml", can be one too
  from=PATH     the program in a file of the repository. The block itself is empty
  predict       a program whose result the reader has to guess
  solution      the answer to an exercise, hidden until the reader asks for it

A block "```hint" is hidden too.

A lesson is one file that makes a page for each level. A line such as `<!-- medium low -->`
says which levels the text after it is for, and `<!-- all -->` ends that.
"""

import html
import json
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / "site" / "content"
ASSETS = ROOT / "site" / "assets"
OUT = ROOT / "build" / "site"
AION = ROOT / "target" / "debug" / "aion"
REPOSITORY = "https://github.com/Vicente-PIlonetto/Aion-Lang"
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
    ("Reference", ["packages", "command-line", "debugging", "editors", "grammar"]),
    ("The project", ["name", "branding", "roadmap", "changelog", "decisions"]),
]
# Activities, and programs to read.
PRACTICE = ["practice-basics", "practice-data", "practice-objects"]
# Files that hold a page for each level, with markers for what is not in all.
BY_LEVEL = [*LESSONS, "libraries", *PRACTICE, "examples"]
# Lessons about what the other levels do not have.
LOW_LESSONS = ["pointers", "arrays", "c-and-rust", "kernels"]
# Activities for this level alone.
LOW_PRACTICE = ["practice-memory"]
ONLY_LOW = LOW_LESSONS + LOW_PRACTICE
LIBRARIES = ["std-db", "std-env", "std-http", "std-io", "std-math", "std-net", "std-os", "std-path", "std-process",
             "std-random", "std-string", "std-time"]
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


# ---- Examples ----


def run_example(files, kind, typed, arguments):
    """Compiles and runs a program that reads `typed`. Returns what it prints."""
    with tempfile.TemporaryDirectory() as directory:
        for name, text in files:
            path = Path(directory) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        command = {"error": "check", "test": "test", "failing": "test"}.get(kind, "run")
        result = subprocess.run([AION, command, files[0][0], *arguments], cwd=directory, text=True,
                                encoding="utf-8", capture_output=True, timeout=60, input=typed)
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


def check_examples(path, bless):
    """Runs the examples of a page and compares them with their output blocks."""
    text = path.read_text(encoding="utf-8")
    blocks = list(FENCE.finditer(text))
    changes = []
    files = []
    for index, block in enumerate(blocks):
        info, code = block[1].split(), block[2]
        is_other = info[:1] != ["aion"]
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
            files = [("main.aion", code)]
        elif kind in ("", "error", "panic", "test", "failing", "predict", "solution"):
            files = [("main.aion", code)]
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
            printed = run_example(files, kind, typed, arguments)
        except Failure as failure:
            raise Failure(f"{path.name}: {failure}\n---\n{code}") from None
        files = []
        has_output = following is not None and following[1] == "output"
        if not has_output:
            if printed:
                raise Failure(f"{path.name}: this example needs an output block:\n{code}")
        elif following[2].rstrip("\n") != printed:
            if not bless:
                raise Failure(f"{path.name}: the output changed to:\n{printed}\n---\n{code}")
            changes.append((following.start(2), following.end(2), printed + "\n"))
    for start, end, printed in reversed(changes):
        text = text[:start] + printed + text[end:]
    if changes:
        path.write_text(text, encoding="utf-8")


# ---- Highlighting ----

KEYWORDS = ("namespace import as public private fn struct class enum interface abstract protected const match let var return if else while loop for in "
            "break continue true false and or not elif pass try catch throw throws "
            "except raise finally null unsafe defer levelDefine async await").split()
# Words that are names elsewhere, and what comes after them as keywords.
KEYWORDS += [r"lock(?=[ ]\w+[ ]in\b)", r"switch(?=[ ][\w\"'(])", r"case(?=[ ][-\w\"'])", r"default(?=:)", r"do(?=[ ]\{|:)"]
TYPES = "int uint i8 i16 i32 i64 u8 u16 u32 u64 i128 u128 float f32 f64 decimal bool string void any list map".split()
AION_TOKEN = re.compile(
    r"(?P<comment>(?://|#)[^\n]*|/\*.*?\*/)"
    r"|(?P<string>(?:\bb)?\"(?:\\.|\{[^{}\n]*\}|[^\"\\\n])*\")"
    r"|(?P<number>\b\d[\w]*(?:\.\d[\w]*)?)"
    rf"|(?P<keyword>\b(?:{'|'.join(KEYWORDS)})\b)"
    rf"|(?P<type>\b(?:{'|'.join(TYPES)}|[A-Z]\w*)\b)"
    r"|(?P<call>\b[a-z_]\w*(?=\())", re.S)
AION_HIGH_TOKEN = re.compile(AION_TOKEN.pattern.replace("(?://|#)", "#"), re.S)
# The reserved words of `import language.portuguese` and the like, from the table of the compiler.
TRANSLATED = re.findall(r'^    \["(.+?)", "(.+?)", "(.+?)"\],$',
                        (ROOT / "crates/aion-lexer/src/language.rs").read_text(encoding="utf-8"), re.M)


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
    token = {"aion": AION_TOKEN, "llvm": LLVM_TOKEN, "asm": ASM_TOKEN,
             "bash": SHELL_TOKEN}.get(language)
    if token is None:
        return html.escape(code)
    is_high = language == "aion" and not re.search(r"levelDefine: *(medium|low)", code)
    if is_high:
        token = AION_HIGH_TOKEN
    if language == "aion":
        token = translated_token(token, code)
    out, end = [], 0
    for match in token.finditer(code):
        out.append(html.escape(code[end:match.start()]))
        out.append(f'<span class="{match.lastgroup}">{html.escape(match[0])}</span>')
        end = match.end()
    return "".join(out) + html.escape(code[end:])


def code_block(info, code):
    words = info.split()
    language = words[0] if words else ""
    code = code.rstrip("\n")
    kind = words[1] if len(words) > 1 else ""
    if language == "output":
        return f'<pre class="output" tabindex="0" aria-label="Output">{html.escape(code)}</pre>'
    if language == "arguments":
        return ('<div class="typed"><div class="file">Started with</div>'
                f'<pre tabindex="0">{html.escape(code)}</pre></div>')
    if language == "input":
        return ('<div class="typed"><div class="file">Typed</div>'
                f'<pre tabindex="0">{html.escape(code)}</pre></div>')
    name = f'<div class="file">{html.escape(kind[5:])}</div>' if kind.startswith("file=") else ""
    if kind.startswith("from="):
        path = kind.removeprefix("from=")
        code = (ROOT / path).read_text(encoding="utf-8").rstrip("\n")
        name = f'<div class="file"><a href="{REPOSITORY}/blob/main/{path}">{html.escape(path)}</a></div>'
    if language == "hint":
        return f'<details class="hint"><summary>Hint</summary><p>{inline(code)}</p></details>'
    return (f'<div class="code vytra-surface">{name}<pre tabindex="0"><code>{highlight(code, language)}'
            "</code></pre></div>")


def activity(kind, program, following):
    """An exercise: what it prints and a solution, or a program and a question about it."""
    given = "".join(code_block(info, code) for info, code in following if info != "output")
    output = next((code for info, code in following if info == "output"), "").rstrip("\n")
    shown = code_block("output", output)
    if kind == "solution":
        return (f'{given}<p class="wanted">It should print:</p>{shown}<details class="solution">'
                f'<summary>Show a solution</summary>{code_block("aion", program)}</details>')
    rows = output.count("\n") + 1
    return (f'{code_block("aion", program)}{given}<form class="predict" hidden>'
            f'<label>What does it print?<textarea class="vytra-input" rows="{rows}" spellcheck="false" '
            'autocapitalize="off" autocomplete="off"></textarea></label>'
            '<button class="vytra-btn">Check</button><p role="status"></p></form>'
            f'<details class="answer"><summary>Show the answer</summary>{shown}</details>')


# ---- Markdown ----
# The part of Markdown these documents use. Anything else is an error or plain text.


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"<[^>]*>|&\w+;", "", text).lower()).strip("-")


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
            return f"{stem}.html" + (f"#{anchor}" if anchor else "")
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
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("```"):
            end = lines.index("```", i + 1)
            info, code = line[3:], "\n".join(lines[i + 1:end])
            i = end + 1
            kind = info.removeprefix("aion ")
            if kind not in ("predict", "solution"):
                out.append(code_block(info, code))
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
            out.append(f'<figure><img src="{match[2]}" alt="{html.escape(match[1])}" '
                       f'width="{width}" height="{height}">'
                       f"<figcaption>{inline(match[3])}</figcaption></figure>")
            i += 1
        elif line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                cells = re.split(r"(?<!\\)\|", lines[i].strip()[1:-1])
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
    text = (ROOT / "docs/grammar/aion.ebnf").read_text(encoding="utf-8")
    return ("# Grammar\n\nThe complete syntax in EBNF, for people who write tools. For "
            "everyone else, [Levels](levels.md) and the syntax pages after it are easier to read.\n\n"
            f"```\n{text}```\n")


def decisions_page():
    entries = "".join(f"- [{title_of(path.read_text(encoding='utf-8'))}]({path.stem}.md)\n"
                      for path in ADRS)
    return ("# Design decisions\n\nEach page records one decision, why it was made and what "
            f"follows from it.\n\n{entries}")


def title_of(text):
    return re.match(r"# (.*)", text)[1].replace("`", "")


def sources():
    """The Markdown and the file to edit for each page."""
    pages = {}
    for name in (name for tab in TABS for name in names_of(tab)):
        path = CONTENT / f"{name}.md"
        lesson, _, level = name.rpartition("-")
        if lesson in {*BY_LEVEL, *ONLY_LOW}:
            text = (CONTENT / f"{lesson}.md").read_text(encoding="utf-8")
            pages[name] = (text_for(level, text), f"site/content/{lesson}.md")
        elif name == "grammar":
            pages[name] = (grammar_page(), "docs/grammar/aion.ebnf")
        elif name == "decisions":
            pages[name] = (decisions_page(), None)
        elif name in DOCUMENTS:
            file = DOCUMENTS[name]
            pages[name] = ((ROOT / file).read_text(encoding="utf-8"), file)
        else:
            pages[name] = (path.read_text(encoding="utf-8"), f"site/content/{name}.md")
    for path in ADRS:
        pages[path.stem] = (path.read_text(encoding="utf-8"), str(path.relative_to(ROOT)))
    return pages


def logo():
    """The emblem without its color, which follows the theme."""
    text = (ROOT / "assets/branding/svg/aion-symbol-minimal.svg").read_text(encoding="utf-8")
    text = text.replace('fill="#8BBCEA"', 'fill="currentColor"')
    return text.replace('role="img" aria-label="AION"', 'width="28" height="28" aria-hidden="true"')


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
    title = TITLES[name].removesuffix(f" at the {level_of(name)} level").removeprefix("Practice: ")
    return title[0].upper() + title[1:]


def tab_of(name):
    """The tab a page is in. Decisions are not listed and belong to the docs."""
    return next((tab for tab in TABS if name in names_of(tab)), "docs")


def layout(title, description, body, kind, tab="", level=""):
    template = (ROOT / "site" / "template.html").read_text(encoding="utf-8")
    values = {"title": html.escape(title), "description": html.escape(description, quote=True),
              "logo": LOGO, "repository": REPOSITORY, "body": body, "kind": kind,
              "tabs": tabs(tab), "level": level}
    return re.sub(r"\{\{(\w+)\}\}", lambda m: values[m[1]], template)


def tabs(current):
    links = []
    for tab in TABS:
        state = ' aria-current="page"' if tab == current else ""
        links.append(f'<a class="vytra-nav__link" href="{names_of(tab)[0]}.html"{state}>{tab.capitalize()}</a>')
    return "\n    ".join(links)


def full_title(name):
    """The title of a page where nothing around it tells its level."""
    title = TITLES[name]
    if name.rpartition("-")[0] in {*BY_LEVEL, *ONLY_LOW}:
        return f"{title} at the {level_of(name)} level"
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
        links.append(f'<a href="{page}.html"{state}>{other.capitalize()}</a>')
    return f'<div class="levels" role="group" aria-label="Level of this page">{"".join(links)}</div>'


def navigation(current):
    out = []
    for section, names in nearby(current):
        links = []
        for name in names:
            here = name == current or (name == "decisions" and current[:4].isdigit())
            state = ' aria-current="page"' if here else ""
            links.append(f'<li><a class="vytra-sidebar__item" href="{name}.html"{state}>'
                         f"{html.escape(short_title(name))}</a></li>")
        out.append(f'<h2 class="vytra-sidebar__label">{section}</h2><ul>{"".join(links)}</ul>')
    return "".join(out)


def page(name, text, source):
    headings = []
    CURRENT.append(name)
    content = markdown(text, headings)
    order = [other for _, names in nearby(name) for other in names]
    if name not in order:
        order = [path.stem for path in ADRS]
    at = order.index(name)
    turns = []
    for label, index in (("Previous", at - 1), ("Next", at + 1)):
        if 0 <= index < len(order):
            other = order[index]
            turns.append(f'<a class="{label.lower()} vytra-surface vytra-card vytra-card--interactive" '
                         f'href="{other}.html"><span>{label}</span>{html.escape(short_title(other))}</a>')
    edit = (f'<p class="edit"><a href="{REPOSITORY}/blob/main/{source}">View the source of this '
            "page</a></p>" if source else "")
    contents = [h for h in headings if h[0] == 2]
    aside = ""
    if len(contents) > 1:
        links = "".join(f'<li><a href="#{i}">{t}</a></li>' for _, i, t in contents)
        aside = f'<nav class="contents" aria-label="On this page"><h2>On this page</h2><ul>{links}</ul></nav>'
    body = (f'<div class="docs"><nav class="pages vytra-surface vytra-sidebar" aria-label="Documentation">'
            f"{level_switch(name)}<details><summary>All pages</summary>{navigation(name)}</details></nav>"
            f'<main id="main"><article>{content}</article>{edit}'
            f'<nav class="turns" aria-label="Nearby pages">{"".join(turns)}</nav></main>{aside}</div>')
    first = re.search(r"<p>(.*?)</p>", content, re.S)
    description = re.sub(r"<[^>]*>", "", first[1]) if first else TITLES[name]
    return layout(f"{full_title(name)} | AION", html.unescape(description), body, "inner",
                  tab_of(name), level_of(name) or ""), headings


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


def home():
    """The front page, with one function as AION, LLVM IR and assembly."""
    with tempfile.TemporaryDirectory() as directory:
        source, module = Path(directory) / "area.aion", Path(directory) / "area.ll"
        source.write_text(HOME_PROGRAM, encoding="utf-8")
        ir = subprocess.run([AION, "build", "area.aion", "--emit-llvm"], cwd=directory, check=True,
                            capture_output=True, text=True).stdout
        module.write_text(ir, encoding="utf-8")
        assembly = subprocess.run(["clang", "-Wno-override-module", "-S", "-o", "-", module],
                                  check=True, capture_output=True, text=True).stdout
    function = HOME_PROGRAM[HOME_PROGRAM.index("fn area"):]
    ir = re.search(r'^define[^\n]*@"aion\.area".*?^\}', ir, re.M | re.S)[0]
    start = re.search(r'^"?_?aion\.area"?:.*\n', assembly, re.M)
    lines = assembly[start.end():].split("\n")
    end = next(i for i, line in enumerate(lines) if re.match(r"\S*func_end|\s*\.size", line))
    # Directives describe the file, not what runs.
    lines = [line for line in lines[:end] if not re.match(r"\s*(\.(?!LBB)|#)", line)]
    assembly = "aion.area:\n" + "\n".join(line.split("#")[0].rstrip() for line in lines)
    text = (CONTENT / "home.html").read_text(encoding="utf-8")
    for name, code, language in (("aion", function, "aion"), ("llvm", ir, "llvm"),
                                 ("asm", assembly, "asm")):
        text = text.replace(f"{{{{{name}}}}}", highlight(code.strip("\n"), language))
    return layout("AION, a compiled language for every level",
                  "AION is a compiled, general-purpose language meant to reach from "
                  "applications down to kernels.", text, "home")


def check_all_shown():
    """Every example of the repository is on the page about them, which also runs it."""
    shown = set(re.findall(r"^```aion from=(\S+)$", (CONTENT / "examples.md").read_text(encoding="utf-8"), re.M))
    for folder in ("examples", "examples/high", "examples/medium", "examples/low"):
        for path in (ROOT / folder).glob("*.aion"):
            if f"{folder}/{path.name}" not in shown:
                raise Failure(f"{folder}/{path.name} is not in site/content/examples.md")


def main():
    bless = "--bless" in sys.argv[1:]
    if not AION.exists():
        raise Failure("build the compiler first, with `cargo build`")
    check_all_shown()
    with ThreadPoolExecutor() as pool:
        list(pool.map(lambda path: check_examples(path, bless), sorted(CONTENT.glob("*.md"))))

    pages = sources()
    PAGES.update(pages)
    TITLES.update({name: title_of(text) for name, (text, _) in pages.items()})
    shutil.rmtree(OUT, ignore_errors=True)
    shutil.copytree(ASSETS, OUT)
    ids, search = {}, []
    for name, (text, source) in pages.items():
        try:
            built, headings = page(name, text, source)
        except Failure as failure:
            raise Failure(f"{name}: {failure}") from None
        (OUT / f"{name}.html").write_text(built, encoding="utf-8")
        ids[name] = {i for _, i, _ in headings}
        search += search_entries(name, markdown(text, []))
    (OUT / "index.html").write_text(home(), encoding="utf-8")
    (OUT / "404.html").write_text(layout(
        "Page not found | AION", "This page does not exist.",
        '<main id="main" class="missing"><h1>This page does not exist</h1><p>It may have moved. '
        'Search above, or start from <a href="/Aion-Lang/install.html">Install</a>.</p></main>',
        "inner").replace('<head>', '<head><base href="/Aion-Lang/">'), encoding="utf-8")
    (OUT / "search.json").write_text(json.dumps(search, ensure_ascii=False), encoding="utf-8")

    # These pages had these addresses before there was one for each level.
    for name in BY_LEVEL:
        target = f"{name}-high.html"
        (OUT / f"{name}.html").write_text(
            f'<!doctype html><html lang="en"><meta charset="utf-8"><title>{TITLES[f"{name}-high"]} | AION</title>'
            f'<link rel="canonical" href="{target}"><script>location.replace("{target}" + location.hash)</script>'
            f'<meta http-equiv="refresh" content="1; url={target}"><a href="{target}">This page has moved</a>',
            encoding="utf-8")

    for file in OUT.glob("*.html"):
        for target in re.findall(r'href="([a-z0-9-]+)\.html(?:#([^"]*))?"',
                                 file.read_text(encoding="utf-8")):
            stem, anchor = target
            if stem != "index" and (stem not in ids or anchor and anchor not in ids[stem]):
                raise Failure(f"{file.name}: broken link to {stem}.html#{anchor}")
    print(f"Built {len(pages) + 2} pages in {OUT.relative_to(ROOT)}")


PAGES, TITLES = {}, {}
# The page being built is the last one.
CURRENT = ["index"]

if __name__ == "__main__":
    try:
        main()
    except Failure as failure:
        sys.exit(f"error: {failure}")
