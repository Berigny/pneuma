"""Closed unit and property compatibility controls for synthetic requests.

A compatible unit family is never enough to identify a property. This
comparison makes no changes to values, authority or the quoted source.
"""
from dataclasses import dataclass
import re
import quantities

# Unit factors to millimetres, milligrams, millilitres and seconds. Only
# checked whole-number forms of the first three are used in value tests.
FAMILIES = {
    "linear": {"mm millimetre millimeter": 1, "cm centimetre centimeter": 10,
               "m metre meter": 1000},
    "mass": {"mg milligram": 1, "g gram": 1000, "kg kilogram": 1000000},
    "volume": {"ml mL millilitre milliliter": 1, "l L litre liter": 1000},
    "time": {"second": 1, "minute": 60, "hour": 3600},
    "angle": {"degree": 1},
}
UNITS = {}
for family, scales in FAMILIES.items():
    for spellings, scale in scales.items():
        for name in spellings.split():
            UNITS[name] = (family, scale)
            if len(name) > 2:
                UNITS[name+"s"] = (family, scale)

LINEAR = frozenset("length height width depth thickness diameter radius circumference "
                   "clearance spacing distance separation span wheelbase".split())
PROPERTIES = {
    "linear": LINEAR, "mass": {"mass", "weight"}, "volume": {"capacity", "volume"},
    "time": {"duration", "interval", "time"}, "angle": {"angle"},
}
DIMENSIONS = frozenset().union(*PROPERTIES.values(), {"count", "area", "temperature"})

# A choice of field comes first. Unsupported units cannot become a
# conversion just because an isolated word looks like a dimension.
def families(text):
    units = set()
    for token in re.findall(r"(?<![\w’'])[^\W_]+", text):
        if token in UNITS:
            units.add(UNITS[token][0])
        elif token.lower() in UNITS and len(token) <= 2:
            units.add("unsupported")
        elif len(token) > 2 and token.lower() in UNITS:
            units.add(UNITS[token.lower()][0])
    if re.search(r"\b(?:inches|feet|yards|pounds|ounces|gallons|mph|psi|lbs|fl oz|km|cm2|m2)\b",
                 text, re.I):
        units.add("unsupported")
    return units


def compatible(text, field, *, motion=False):
    if re.search(r"\bper (?:second|minute|hour)\b", text, re.I):
        return "rate" in field and families(text) == {"time"}
    units = families(text)
    if not units:
        return True
    if len(units) != 1:
        return False
    if motion and units == {"linear"} and "travel" in field:
        return True
    return bool(field & PROPERTIES.get(next(iter(units)), set()))


@dataclass(frozen=True)
class Quantity:
    subject: str
    field: str
    literal: str

    def amount(self):
        if not self.subject or not self.field.strip():
            return None
        if not re.fullmatch(r"(?:0|[1-9][0-9]{0,3}) [A-Za-z]+", self.literal):
            return None
        if quantities.measurement(self.field, self.literal) is not True:
            return None
        value, spelling = self.literal.split()
        if spelling not in UNITS:
            return None
        family, scale = UNITS[spelling]
        return family, int(value) * scale


def equivalent(left, right):
    """Arithmetic comparator only, after independent source admission."""
    if (left.subject, left.field) != (right.subject, right.field):
        return False
    a, b = left.amount(), right.amount()
    return a is not None and a == b
