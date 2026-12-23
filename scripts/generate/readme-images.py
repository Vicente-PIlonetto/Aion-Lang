#!/usr/bin/env python3
"""Draws the README images in docs/images. Needs only Python and a built compiler.

    cargo build && python3 scripts/generate/readme-images.py

Colors, radii and fonts are the design tokens of Vytra UI
(https://github.com/Vicente-PIlonetto/VytraUI). The terminal image shows what the
compiler really prints for the program in ERROR_DEMO.
"""

import subprocess
import tempfile
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
IMAGES = ROOT / "docs" / "images"

THEMES = {
    "dark": dict(bg="#10141c", text="#f1f5f9", muted="#a3aec2", accent="#8bbcea",
                 on_accent="#10141c", glass="#1a1f29", line="#ffffff", line_opacity=".14",
                 danger="#f2a7a0"),
    "light": dict(bg="#eef2f7", text="#10141c", muted="#4a5568", accent="#2f6ea8",
                  on_accent="#ffffff", glass="#ffffff", line="#10141c", line_opacity=".12",
                  danger="#b4382c"),
}
SANS = "Inter, 'Segoe UI', system-ui, -apple-system, sans-serif"
MONO = "'JetBrains Mono', ui-monospace, SFMono-Regular, Consolas, monospace"

ERROR_DEMO = """\
levelDefine: medium

fn main() {
    let total = 6 * 7
    total = total + 1
    println(total + true)
}
"""


def tile(t, x, y, w, h, fill=None):
    if fill:
        return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="{fill}"/>'
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="{t["glass"]}" '
            f'stroke="{t["line"]}" stroke-opacity="{t["line_opacity"]}"/>')


def text(x, y, content, size, fill, font=SANS, extra=""):
    return (f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" '
            f'fill="{fill}" {extra}>{escape(content)}</text>')


def banner(t):
    mark = [(70, 0, 1), (35, 42, 0.6), (105, 42, 0.6), (0, 84, 1), (70, 84, 0.6), (140, 84, 1)]
    squares = "".join(
        f'<rect x="{x}" y="{y}" width="28" height="28" rx="2" opacity="{o}"/>' for x, y, o in mark)
    # Steps going down from applications to the machine.
    steps = "".join(
        f'<rect x="{136 + 28 * i}" y="{140 + 9 * i}" width="20" height="{64 - 9 * i}" rx="1" '
        f'fill="{t["accent"]}" opacity="{1 if i % 2 == 0 else 0.5}"/>' for i in range(7))
    caption = 'letter-spacing="1"'
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 300" width="1200" height="300" role="img" aria-label="AION Lang. One language. Every level.">
<defs><radialGradient id="glow" cx="0.15" cy="0.2" r="0.6">
<stop offset="0" stop-color="{t['accent']}" stop-opacity="0.22"/>
<stop offset="1" stop-color="{t['accent']}" stop-opacity="0"/>
</radialGradient></defs>
<rect width="1200" height="300" rx="8" fill="{t['bg']}"/>
<rect width="1200" height="300" rx="8" fill="url(#glow)"/>
<g transform="translate(64 40)" fill="{t['accent']}">{squares}</g>
{text(64, 232, "AION Lang", 64, t["text"], extra='font-weight="300" letter-spacing="-1.5"')}
{text(66, 268, "One language. Every level.", 18, t["muted"])}
<g transform="translate(672 40)">
{tile(t, 0, 0, 232, 104, t["accent"])}
{text(20, 32, "SOURCE", 12, t["on_accent"], extra=caption)}
{text(20, 78, "fn main()", 26, t["on_accent"], MONO)}
{tile(t, 244, 0, 220, 104)}
{text(264, 32, "BACKEND", 12, t["muted"], extra=caption)}
{text(264, 78, "LLVM", 32, t["text"], extra='font-weight="300"')}
{tile(t, 0, 116, 104, 104)}
{text(20, 148, "INT", 12, t["muted"], extra=caption)}
{text(20, 194, "64", 32, t["text"], extra='font-weight="300"')}
{tile(t, 116, 116, 232, 104)}
{steps}
{tile(t, 360, 116, 104, 104)}
{text(380, 148, "OUTPUT", 12, t["muted"], extra=caption)}
{text(380, 192, "native", 20, t["text"], extra='font-weight="300"')}
</g>
</svg>
"""


def compiler_output():
    with tempfile.TemporaryDirectory() as temp:
        (Path(temp) / "demo.aion").write_text(ERROR_DEMO)
        compiler = ROOT / "target" / "debug" / "aion"
        result = subprocess.run([compiler, "check", "demo.aion"], cwd=temp,
                                capture_output=True, text=True)
    assert result.returncode == 1 and result.stderr.startswith("error:"), result
    return result.stderr.rstrip("\n").split("\n")


def errors(t, lines):
    height = 92 + 24 * (len(lines) + 1)
    body = []
    for i, line in enumerate(["$ aion check demo.aion", *lines]):
        weight = ""
        if line.startswith("error:"):
            color, weight = t["danger"], 'font-weight="600"'
        elif "^" in line or line.startswith("$") or "= help:" in line:
            color = t["accent"]
        elif "-->" in line or line.strip() == "|":
            color = t["muted"]
        else:
            color = t["text"]
        body.append(text(32, 84 + 24 * i, line, 15, color, MONO, f'xml:space="preserve" {weight}'))
    # The bar at the top echoes the tiles of the mark.
    label = escape("Error messages printed by aion check: " + " ".join(
        line for line in lines if line.startswith("error:")), quote=True)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 840 {height}" width="840" height="{height}" role="img" aria-label="{label}">
<rect x=".5" y=".5" width="839" height="{height - 1}" rx="8" fill="{t['bg']}" stroke="{t['line']}" stroke-opacity="{t['line_opacity']}"/>
<path d="M.5 44V8.5a8 8 0 0 1 8-8h823a8 8 0 0 1 8 8V44z" fill="{t['glass']}"/>
<path d="M1 44.5h838" stroke="{t['line']}" stroke-opacity="{t['line_opacity']}"/>
<g fill="{t['accent']}"><rect x="32" y="17" width="10" height="10" rx="2"/><rect x="47" y="17" width="10" height="10" rx="2" opacity=".6"/><rect x="62" y="17" width="10" height="10" rx="2" opacity=".3"/></g>
{chr(10).join(body)}
</svg>
"""


def main():
    IMAGES.mkdir(parents=True, exist_ok=True)
    lines = compiler_output()
    for name, theme in THEMES.items():
        (IMAGES / f"banner-{name}.svg").write_text(banner(theme))
        (IMAGES / f"errors-{name}.svg").write_text(errors(theme, lines))


if __name__ == "__main__":
    main()
