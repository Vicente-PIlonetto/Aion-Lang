#!/usr/bin/env python3
"""Makes the icons of each system, and the emblem as text, from the SVG files in
assets/branding/svg.

Needs `rsvg-convert` (librsvg). Run it after changing one of those files."""

import re
import struct
import subprocess
import zlib
from pathlib import Path
from textwrap import dedent

ROOT = Path(__file__).resolve().parents[2]
BRANDING = ROOT / "assets" / "branding"
SVG = BRANDING / "svg"
ICONS = BRANDING / "icons"
VSCODE = ROOT / "editors" / "vscode" / "icons"
SITE = ROOT / "site" / "assets"
BACKGROUND = "#10141C"

# Up to this size the lines of the faces and the outline of the document would blur.
SMALL = 32


def tile(size):
    """The emblem on a dark square with straight corners, which works on any background."""
    name = "isimud-symbol-minimal" if size <= SMALL else "isimud-symbol-flat"
    text = (SVG / f"{name}.svg").read_text(encoding="utf-8")
    x, y, width, height = map(float, re.search(r'viewBox="([^"]+)"', text)[1].split())
    # Small icons need every pixel, larger ones the margins that systems expect.
    margin, inset = (0.06, 0) if size <= SMALL else (0.08, 0.05)
    side = width / (1 - 2 * (margin + inset))
    left, top = x - (side - width) / 2, y - (side - height) / 2
    edge = side * inset
    square = side - 2 * edge
    paths = "".join(re.findall(r"  <path.*\n", text))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left:.1f} {top:.1f} {side:.1f} {side:.1f}" '
            f'role="img" aria-label="Isimud">\n  <rect x="{left + edge:.1f}" y="{top + edge:.1f}" '
            f'width="{square:.1f}" height="{square:.1f}" fill="{BACKGROUND}"/>\n'
            f"{paths}</svg>\n")


def document(size):
    name = "isimud-symbol-minimal" if size <= SMALL else "isimud-file-icon"
    return (SVG / f"{name}.svg").read_text(encoding="utf-8")


def png(svg, size):
    data = subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size)],
                          input=svg.encode(), capture_output=True, check=True).stdout
    if data[25] == 6:
        return data
    # A square that covers all of the picture comes without transparency, which the formats have.
    raw = b"".join(b"\0" + row for row in pixels(data))
    chunks = [(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)),
              (b"IDAT", zlib.compress(raw, 9)), (b"IEND", b"")]
    return data[:8] + b"".join(struct.pack(">I", len(body)) + kind + body +
                               struct.pack(">I", zlib.crc32(kind + body)) for kind, body in chunks)


def pixels(data):
    """The rows as RGBA of a PNG with 8-bit RGB or RGBA, which is what `rsvg-convert` writes."""
    width, height, depth, color, _, _, interlaced = struct.unpack(">IIBBBBB", data[16:29])
    if (depth, interlaced) != (8, 0) or color not in (2, 6):
        raise SystemExit("expected a PNG with 8-bit RGB or RGBA")
    step = 3 if color == 2 else 4
    at, packed = 8, b""
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at:at + 8])
        if kind == b"IDAT":
            packed += data[at + 8:at + 8 + length]
        at += length + 12
    raw, stride, rows, above = zlib.decompress(packed), width * step, [], bytes(width * step)
    for y in range(height):
        start = y * (stride + 1)
        kind, row = raw[start], bytearray(raw[start + 1:start + 1 + stride])
        for x in range(stride):
            left = row[x - step] if x >= step else 0
            corner = above[x - step] if x >= step else 0
            up = above[x]
            if kind == 1:
                row[x] = (row[x] + left) & 255
            elif kind == 2:
                row[x] = (row[x] + up) & 255
            elif kind == 3:
                row[x] = (row[x] + (left + up) // 2) & 255
            elif kind == 4:
                guess = left + up - corner
                nearest = min((left, up, corner), key=lambda v: abs(guess - v))
                row[x] = (row[x] + nearest) & 255
        rows.append(bytes(row) if step == 4 else
                    b"".join(bytes(row[x:x + 3]) + b"\xff" for x in range(0, stride, 3)))
        above = row
    return rows


def ico(draw):
    """Bitmaps up to 128 pixels, which every program reads, and a PNG for 256."""
    entries, images = [], []
    sizes = [16, 24, 32, 48, 64, 128, 256]
    offset = 6 + 16 * len(sizes)
    for size in sizes:
        image = png(draw(size), size)
        if size < 256:
            rows = [b"".join(bytes((r[x + 2], r[x + 1], r[x], r[x + 3])) for x in range(0, len(r), 4))
                    for r in reversed(pixels(image))]
            mask = bytes((size + 31) // 32 * 4 * size)
            image = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
            image += b"".join(rows) + mask
        entries.append(struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(image), offset))
        images.append(image)
        offset += len(image)
    return struct.pack("<HHH", 0, 1, len(sizes)) + b"".join(entries) + b"".join(images)


def pack(channel):
    """The run-length encoding of ICNS: up to 128 bytes as they are, or 3 to 130 equal ones."""
    out, plain, at = bytearray(), bytearray(), 0

    def flush():
        for start in range(0, len(plain), 128):
            part = plain[start:start + 128]
            out.append(len(part) - 1)
            out.extend(part)
        plain.clear()

    while at < len(channel):
        run = 1
        while run < 130 and at + run < len(channel) and channel[at + run] == channel[at]:
            run += 1
        if run >= 3:
            flush()
            out.extend((run + 125, channel[at]))
        else:
            plain.extend(channel[at:at + run])
        at += run
    flush()
    return bytes(out)


def icns(draw):
    parts = []
    for kind, size in [("ic04", 16), ("ic05", 32)]:
        flat = b"".join(pixels(png(draw(size), size)))
        parts.append((kind, b"ARGB" + b"".join(pack(flat[i::4]) for i in (3, 0, 1, 2))))
    # Those for screens with twice the density use the drawing of the size they are shown at.
    for kind, size, shown in [("ic07", 128, 128), ("ic08", 256, 256), ("ic09", 512, 512),
                              ("ic10", 1024, 512), ("ic11", 32, 16), ("ic12", 64, 32),
                              ("ic13", 256, 128), ("ic14", 512, 256)]:
        parts.append((kind, png(draw(shown), size)))
    body = b"".join(kind.encode() + struct.pack(">I", len(data) + 8) + data for kind, data in parts)
    return b"icns" + struct.pack(">I", len(body) + 8) + body


# By the covered quarters of a character: top left, top right, bottom left, bottom right.
ASCII = {
    "0000": " ", "1111": "8", "1100": '"', "0011": "o", "1010": "8", "0101": "8", "1001": "8", "0110": "8",
    "1000": "'", "0100": "'", "0010": ".", "0001": ".", "0111": "d", "1011": "b", "1101": "Y", "1110": "P",
}


def text_art(name, width):
    """The emblem in half blocks and in ASCII. A character is twice as tall as wide."""
    detail = 8  # Pixels in half the width of a character.
    svg = (SVG / f"{name}.svg").read_text(encoding="utf-8")
    alpha = [row[3::4] for row in pixels(png(svg, width * 2 * detail))]

    def covered(x, y, w, h):
        """Whether the emblem covers at least half of these pixels."""
        return sum(sum(row[x:x + w]) for row in alpha[y:y + h]) * 2 >= 255 * w * h

    blocks, ascii_ = [], []
    for top in range(0, width * 2 * detail, 4 * detail):
        block_row, ascii_row = "", ""
        for left in range(0, width * 2 * detail, 2 * detail):
            halves = [covered(left, top + y, 2 * detail, 2 * detail) for y in (0, 2 * detail)]
            quarters = [covered(left + x, top + y, detail, 2 * detail)
                        for y in (0, 2 * detail) for x in (0, detail)]
            block_row += " ▄▀█"[halves[0] * 2 + halves[1]]
            ascii_row += ASCII["".join(str(int(quarter)) for quarter in quarters)]
        blocks.append(block_row.rstrip())
        ascii_.append(ascii_row.rstrip())
    return [dedent("\n".join(rows).strip("\n") + "\n") for rows in (blocks, ascii_)]


def save(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data.encode() if isinstance(data, str) else data)
    print(f"{path.relative_to(ROOT)}: {path.stat().st_size} bytes")


def seal():
    """A part of the band that a cylinder seal leaves on clay: the emblem beside the name in
    cuneiform, between two lines. It repeats, and the site gives it its color."""
    def drawing(name, x, y, height):
        text = (SVG / f"{name}.svg").read_text(encoding="utf-8")
        _, _, width, tall = map(float, re.search(r'viewBox="([^"]+)"', text)[1].split())
        scale = height / tall
        paths = re.sub(r' fill="[^"]+"', "", "".join(re.findall(r"  <path.*\n", text)).strip())
        return width * scale, f'  <g transform="translate({x:.1f} {y:.1f}) scale({scale:.4f})">{paths}</g>\n'

    emblem, first = drawing("isimud-symbol-flat", 0, 12, 76)
    name, second = drawing("isimud-cuneiform", emblem + 22, 27, 46)
    width = emblem + name + 44
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.0f} 100" width="{width:.0f}" height="100">\n'
            f'  <path d="M0 0H{width:.0f}V3H0ZM0 97H{width:.0f}V100H0Z"/>\n{first}{second}</svg>\n')


def main():
    for name, draw in [("isimud", tile), ("isimud-file", document)]:
        save(ICONS / "windows" / f"{name}.ico", ico(draw))
        save(ICONS / "macos" / f"{name}.icns", icns(draw))
    # The folders and names of the icon themes of freedesktop.org.
    for size in [16, 24, 32, 48, 64, 128, 256, 512]:
        folder = ICONS / "linux" / "hicolor" / f"{size}x{size}"
        save(folder / "apps" / "isimud.png", png(tile(size), size))
        save(folder / "mimetypes" / "text-x-isimud.png", png(document(size), size))
    folder = ICONS / "linux" / "hicolor" / "scalable"
    save(folder / "apps" / "isimud.svg", tile(512))
    save(folder / "mimetypes" / "text-x-isimud.svg", document(512))

    save(VSCODE / "isimud.png", png(tile(256), 256))
    for theme, name in [("dark", "isimud-symbol-minimal"), ("light", "isimud-symbol-minimal-dark")]:
        save(VSCODE / f"file-{theme}.svg", (SVG / f"{name}.svg").read_bytes())
    save(SITE / "icon.svg", tile(32))
    save(SITE / "seal.svg", seal())

    for size, name, width in [("full", "isimud-symbol-flat", 48), ("compact", "isimud-symbol-minimal", 24)]:
        blocks, ascii_ = text_art(name, width)
        save(BRANDING / "terminal" / f"{size}-blocks.txt", blocks)
        save(BRANDING / "terminal" / f"{size}-ascii.txt", ascii_)


main()
