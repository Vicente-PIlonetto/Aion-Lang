#!/usr/bin/env python3
"""Checks the files in assets/branding: real vectors, clean transparency, and complete icons."""

import re
import struct
import xml.etree.ElementTree as ET
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BRANDING = ROOT / "assets" / "branding"
COLORS = {"#10141C", "#8BBCEA", "#F1F5F9", "#A3AEC2", "#FFFFFF"}
SHAPES = {"svg", "path", "rect"}


def check(condition, message):
    if not condition:
        raise SystemExit(f"error: {message}")


def png_size(data):
    check(data[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG")
    width, height, depth, color = struct.unpack(">IIBB", data[16:26])
    check((depth, color) == (8, 6), "a PNG without 8-bit transparency")
    return width, height


def border_is_clear(data):
    """Whether the first row is fully transparent. Its filter can only repeat zeros."""
    at, packed = 8, b""
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at:at + 8])
        packed += data[at + 8:at + 8 + length] if kind == b"IDAT" else b""
        at += length + 12
    return not any(zlib.decompress(packed)[1:png_size(data)[0] * 4 + 1])


def check_svg(path):
    text = path.read_text(encoding="utf-8")
    names = {element.tag.split("}")[1] for element in ET.fromstring(text).iter()}
    check(names <= SHAPES, f"{path}: only paths are allowed, found {names - SHAPES}")
    check("data:" not in text and "href" not in text, f"{path}: refers to another image")
    colors = set(re.findall(r'fill="([^"]+)"', text))
    check(colors <= COLORS, f"{path}: colors outside the palette: {colors - COLORS}")


def check_ico(path):
    data = path.read_bytes()
    _, kind, count = struct.unpack("<HHH", data[:6])
    sizes = []
    for index in range(count):
        width, _, _, _, _, depth, length, offset = struct.unpack("<BBBBHHII", data[6 + index * 16:22 + index * 16])
        check(depth == 32 and offset + length <= len(data), f"{path}: broken entry {index}")
        sizes.append(width or 256)
    check(kind == 1 and sizes == [16, 24, 32, 48, 64, 128, 256], f"{path}: has sizes {sizes}")


def check_icns(path):
    data = path.read_bytes()
    check(data[:4] == b"icns" and struct.unpack(">I", data[4:8])[0] == len(data), f"{path}: broken")
    at, found = 8, {}
    while at < len(data):
        kind, length = struct.unpack(">4sI", data[at:at + 8])
        body = data[at + 8:at + length]
        found[kind.decode()] = None if body[:4] == b"ARGB" else png_size(body)[0]
        at += length
    check(found == {"ic04": None, "ic05": None, "ic07": 128, "ic08": 256, "ic09": 512, "ic10": 1024,
                    "ic11": 32, "ic12": 64, "ic13": 256, "ic14": 512}, f"{path}: has {found}")


def check_text_art(path):
    size, kind = path.stem.split("-")
    rows = path.read_text(encoding="utf-8").splitlines()
    width, height = {"full": (32, 24), "compact": (22, 12)}[size]
    check(height - 1 <= len(rows) <= height and max(map(len, rows)) <= width, f"{path}: wrong size")
    allowed = set(" ▄▀█") if kind == "blocks" else set(" 8\"'.odbYP")
    check(set("".join(rows)) <= allowed, f"{path}: unexpected characters")


def main():
    vectors = [*BRANDING.rglob("*.svg"), *(ROOT / "editors/vscode/icons").glob("*.svg"),
               ROOT / "site/assets/icon.svg"]
    for path in vectors:
        check_svg(path)
    glass = sorted((BRANDING / "png").glob("*.png"))
    for path in glass:
        data = path.read_bytes()
        check(png_size(data) == (1024, 1024), f"{path}: not 1024 pixels")
        check(border_is_clear(data), f"{path}: the background is not clear")
    linux = list((BRANDING / "icons/linux").rglob("*.png"))
    for path in linux:
        size = int(path.parent.parent.name.split("x")[0])
        check(png_size(path.read_bytes()) == (size, size), f"{path}: wrong size")
    art = list((BRANDING / "terminal").glob("*.txt"))
    for path in art:
        check_text_art(path)
    for name in ["isimud", "isimud-file"]:
        check_ico(BRANDING / f"icons/windows/{name}.ico")
        check_icns(BRANDING / f"icons/macos/{name}.icns")
    check(len(vectors) == 13 and len(glass) == 1 and len(linux) == 16 and len(art) == 4,
          "files are missing")
    print("The brand files are fine")


main()
