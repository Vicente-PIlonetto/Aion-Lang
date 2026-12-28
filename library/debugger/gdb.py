"""Shows the strings, lists and maps of Isimud programs in gdb. `isimud debug` loads it."""

import gdb
import gdb.printing


def items_of(value):
    """The address of the first item after the header, and how many there are."""
    object = value.dereference()
    items = object["items"]
    first = items.type.target().pointer()
    return items.address.cast(first), int(object["length"])


class Text:
    def __init__(self, value):
        self.value = value

    def to_string(self):
        if not self.value:
            return "<no value>"
        first, length = items_of(self.value)
        return first.lazy_string("utf-8", length=length)

    def display_hint(self):
        return "string" if self.value else None


class Items:
    def __init__(self, value):
        self.value = value

    def to_string(self):
        if not self.value:
            return "<no value>"
        length = items_of(self.value)[1]
        return None if length else "{}"

    def each(self):
        if self.value:
            first, length = items_of(self.value)
            for index in range(length):
                yield index, first[index]


class List(Items):
    def children(self):
        for index, item in self.each():
            yield str(index), item

    def display_hint(self):
        return "array"


class Map(Items):
    def children(self):
        for index, entry in self.each():
            yield f"key {index}", entry["key"]
            yield f"value {index}", entry["value"]

    def display_hint(self):
        return "map"


class Decimal:
    def __init__(self, value):
        self.value = value

    def to_string(self):
        digits = int(self.value["low"]) | int(self.value["high"]) << 64
        sign = "-" if digits >> 127 else ""
        digits = str(2**128 - digits if sign else digits)
        scale = int(self.value["scale"])
        digits = digits.rjust(scale + 1, "0")
        point = len(digits) - scale
        return sign + digits[:point] + ("." + digits[point:] if scale else "")


class Char:
    def __init__(self, value):
        self.value = value

    def to_string(self):
        code = int(self.value)
        escapes = {0: "\\0", 9: "\\t", 10: "\\n", 13: "\\r", 39: "\\'", 92: "\\\\"}
        # Before a variable has its value, anything can be there.
        is_known = code < 0xD800 or 0xE000 <= code < 0x110000
        return "'" + escapes.get(code, chr(code)) + "'" if is_known else f"<no value: {code}>"


PRINTERS = {"isimud.string": Text, "isimud.list": List, "isimud.map": Map}


def printer_of(value):
    kind = value.type.strip_typedefs()
    if kind.name == "isimud.decimal":
        return Decimal(value)
    # Unlike the one of C, which has 1 byte.
    if kind.name == "char" and kind.sizeof == 4:
        return Char(value)
    if kind.code != gdb.TYPE_CODE_PTR:
        return None
    printer = PRINTERS.get(kind.target().name)
    return printer(value) if printer else None


printer_of.__name__ = "isimud"
gdb.printing.register_pretty_printer(None, printer_of, replace=True)
