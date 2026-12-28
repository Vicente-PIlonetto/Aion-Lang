#!/usr/bin/env python3
"""Prints the tables of upper and lower case letters in library/runtime/isimud_rt.c.

    python3 scripts/generate/case-table.py

The data comes from the Unicode database of Python. A letter is left out if its other
case is several characters or takes another number of bytes in UTF-8.
"""

import unicodedata


def pairs(convert):
    for code in range(0x80, 0x110000):
        if 0xD800 <= code < 0xE000:
            continue
        other = convert(chr(code))
        if len(other) == 1 and other != chr(code) and \
                len(other.encode()) == len(chr(code).encode()):
            yield code, ord(other) - code


def ranges(convert):
    """Joins letters at the same distance from their other case, one or two apart."""
    found = []
    for code, change in pairs(convert):
        if found and found[-1][3] == change:
            first, last, step, _ = found[-1]
            if code - last in (1, 2) and (first == last or step == code - last):
                found[-1] = (first, code, code - last, change)
                continue
        found.append((code, code, 1, change))
    return found


def show(name, table):
    print(f"static const LetterRange {name}[] = {{")
    line = "   "
    for first, last, step, change in table:
        entry = f" {{{first:#x}, {last:#x}, {step}, {change}}},"
        if len(line + entry) > 100:
            print(line)
            line = "   "
        line += entry
    print(line)
    print("};")


print(f"/* Unicode {unicodedata.unidata_version}. */")
show("TO_LOWER", ranges(str.lower))
show("TO_UPPER", ranges(str.upper))
