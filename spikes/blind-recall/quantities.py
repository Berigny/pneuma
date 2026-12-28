"""Closed whole-number measurements. No unit conversions or changes to quoted text."""

import re


_SMALL = "zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen".split()
_TENS = "twenty thirty forty fifty sixty seventy eighty ninety".split()
_NUMBERS = set(_SMALL + _TENS)
_NUMBERS.update(tens + sep + ones for tens in _TENS for sep in (" ", "-") for ones in _SMALL[1:10])
_UNITS = {
    "length": ("metre", "meter", "millimetre", "millimeter", "centimetre", "centimeter"),
    "volume": ("litre", "liter", "millilitre", "milliliter"),
    "mass": ("gram", "kilogram", "milligram"),
    "count": ("sheet", "page", "item", "seat", "piece"),
}
_SYMBOLS = {
    "length": {"m", "cm", "mm"}, "volume": {"l", "L", "ml", "mL"},
    "mass": {"mg", "g", "kg"}, "surface": {"gsm"},
}
_ATTRIBUTES = {
    **{word: ("length",) for word in ("length", "height", "width", "depth", "thickness", "diameter", "size", "scale")},
    "capacity": ("volume", "count"), "volume": ("volume",), "count": ("count",),
    "weight": ("mass", "surface"), "mass": ("mass",),
}


_APPROXIMATE = frozenset("""
    a an single double triple several few many some dozens dozen handful numerous multiple half quarter
    hundred thousand million couple various roughly nearly approximately about
    around over under almost more less at least maximum minimum
""".split())
_UNIT_WORDS = {word for units in _UNITS.values() for unit in units for word in (unit, unit + "s")}
_UNIT_WORDS.update(symbol.lower() for symbols in _SYMBOLS.values() for symbol in symbols)
# These are hints to withhold, never a licence to interpret unsupported units.
_UNIT_WORDS.update("""
    pint pints quart quarts gallon gallons ounce ounces pound pounds
    inch inches foot feet yard yards mile miles ml cl dl lb lbs oz fl km ft gal
""".split())


# A capital letter on each word does not establish a compound colour.
# Require a recognised tone or colour modifier and an explicit colour.
_COLOURS = frozenset("""
    black blue brown cyan green grey gray indigo magenta orange pink purple red violet
    white yellow amber aquamarine azure beige bronze burgundy coral copper cream crimson
    gold jade lavender lilac maroon mauve mint navy ochre olive rose rust scarlet
    silver tan teal turquoise vermilion
""".split())
_TONES = _COLOURS | frozenset("""
    bright burnt dark deep dull dusty electric forest hot icy light lime midnight
    muted pale pastel royal sea sky slate soft vivid warm cool jet off ice
""".split())


def _other_field(attribute, words):
    """Reserve measurement-shaped phrases before ordinary title-case labels."""
    head, tail = words[0].casefold(), words[-1].casefold()
    stem = head.split("-", 1)[0]
    if len(words) == 1:
        # A compact identifier in an explicit code field is not a size.
        # It still has to satisfy the original literal and evidence checks.
        if (attribute in {"code", "identifier", "number", "id"}
                and re.fullmatch(r"[0-9]+[A-Za-z]", words[0])):
            return None
        if (re.fullmatch(r"[0-9]+[a-z]+", head) or (len(head) > 2 and head in _UNIT_WORDS)
                or ("-" in head and (stem in _NUMBERS or stem in _APPROXIMATE))):
            return False
        return None
    if attribute in {"colour", "color", "shade", "tint", "hue"}:
        if len(words) == 2 and head in _TONES and tail in _COLOURS:
            return None
        return False
    if tail in _UNIT_WORDS:
        return False
    if stem in _NUMBERS or stem in _APPROXIMATE or stem[0].isnumeric():
        # A bounded descriptive adjective is still subject to the old
        # label rules. It supplies no interpreted number or unit.
        if len(words) == 2 and head in _NUMBERS and tail in {"legged", "sided", "wheeled"}:
            return None
        return False
    return None


def measurement(field, value):
    """Return True for a checked quantity, False for an unsafe one, None for an ordinary label."""
    if value is None:
        return None
    if any(not c.isprintable() for c in value):
        return False
    words = value.split()
    if not words:
        return False
    attribute = field.split()[-1]
    if attribute not in _ATTRIBUTES:
        return _other_field(attribute, words)
    first = words[0].casefold().split("-")[0]
    if not words[0][0].isnumeric() and first not in _NUMBERS:
        if len(words) > 1 or first in _APPROXIMATE or first in _UNIT_WORDS:
            return False
        return None
    if not 2 <= len(words) <= 3:
        return False
    number, unit = " ".join(words[:-1]).lower(), words[-1]
    # Preserve explicit mixed-fraction lengths from the earlier reader.
    if re.fullmatch("[1-9][0-9]{0,3}[¼½¾⅛⅜⅝⅞]", number):
        return "length" in _ATTRIBUTES[attribute] and unit in _SYMBOLS["length"]
    if not value.isascii() or not (re.fullmatch(r"0|[1-9][0-9]{0,3}", number) or number in _NUMBERS):
        return False
    suffix = "" if number in ("one", "1") else "s"
    for dimension in _ATTRIBUTES.get(attribute, ()):
        if unit in _SYMBOLS.get(dimension, ()):
            return True
        if any(unit.lower() == name + suffix for name in _UNITS.get(dimension, ())):
            return True
    return False
