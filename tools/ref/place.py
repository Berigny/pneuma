"""Placement in plain code, in Python (docs/contracts/place.md).

Standard library only. This is the reference that spikes/vectors/place/
comes from; the crate pneuma-place is the second implementation, and where
the two disagree the contract decides. Section numbers below are the
contract's.

    media_essence(text)                          a declared media type (1.2)
    TypeList(types)                              the type list (1.3)
    default_place(parts, open, types, without)   the default place (2)
    evidences(placed, mode)                      evidencing a mode (3)
    is_unmet(placed, open, without)              unmet pairs (4.2)
    is_uncovered(placed, open, without)          uncovered records (4.3)

The modes, pairs and trios are written here from design 3's lists, not
read from the crate pneuma-lattice, so the two sides stay independent. A
category is a tuple of its slots: (12,) is the pair Text+Actions, (12, 3)
its kind in slot 3. Every check is explicit, never `assert`, so
`python3 -O` keeps them.
"""

import re

# The six modes in block order: mode b is block b, 1 to 6 (design 3).
MODES = ("Text", "Images", "Sound", "Motion", "Measurements", "Actions")
# Design 3's pairs and trios, by block.
PAIRS = {
    7: ("Images", "Sound"), 8: ("Images", "Actions"), 9: ("Sound", "Measurements"),
    10: ("Measurements", "Actions"), 11: ("Text", "Sound"), 12: ("Text", "Actions"),
    13: ("Sound", "Motion"), 14: ("Motion", "Actions"), 15: ("Text", "Images"),
    16: ("Text", "Measurements"), 17: ("Images", "Motion"), 18: ("Motion", "Measurements"),
}
TRIOS = {
    19: ("Text", "Images", "Sound"), 20: ("Text", "Images", "Actions"),
    21: ("Text", "Sound", "Measurements"), 22: ("Text", "Measurements", "Actions"),
    23: ("Images", "Sound", "Motion"), 24: ("Images", "Motion", "Actions"),
    25: ("Sound", "Motion", "Measurements"), 26: ("Motion", "Measurements", "Actions"),
}
BLOCK_MODES = {**{b: (m,) for b, m in enumerate(MODES, 1)}, **PAIRS, **TRIOS}
BLENDS = tuple(range(7, 27))
BLOCKS = 27
SLOTS = 26
MAX_DEPTH = 3

# The part kinds a record declares (section 1.1), and those the type list
# names by kind; an attachment is named by its media type.
PART_KINDS = ("text", "tool-use", "tool-result", "attachment")
KIND_ENTRIES = ("text", "tool-use", "tool-result")

# The enums of the contract, each in the order of its ALL.
TYPE_RULES = ("by-kind", "media-exact", "media-wildcard", "fallback", "open-blend", "lowest-block",
              "first-in-block-order", "also-entries")
COUNT_RULES = ("opposite-left-out", "held-by-some-blend", "open-blend-meets", "unmet-is-uncovered",
               "unfit-kinds")
ERRORS = ("unknown-entry", "repeated-entry", "overlapping-entry")

# A record none of whose parts gives a mode is placed here (reading 6).
FALLBACK = "Text"

# RFC 6838's restricted name: what a declared media type's type and subtype
# are, in any case, and a type list's entry, in lowercase only.
NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126}")
ENTRY_NAME = re.compile(r"[a-z0-9][a-z0-9!#$&^_.+-]{0,126}")
ADDRESS = re.compile(r"b(0|[1-9][0-9]?)((?:-s(?:[1-9][0-9]?))*)")


def block_of(mode):
    return MODES.index(mode) + 1


def opposite(mode):
    """Mode b is opposite mode b + 3 (design 3)."""
    return MODES[(MODES.index(mode) + 3) % 6]


def mode_list(modes):
    """Modes in block order."""
    return sorted(set(modes), key=block_of)


# ---------------------------------------------------------------------------
# Categories, places and open sets


def parse_category(text):
    """An address such as b12 or b12-s3-s5 as a tuple of slots, or None: a
    block 0 to 26, then up to two kind slots 1 to 26, in decimal without a
    leading zero; the core has no kinds."""
    if not isinstance(text, str):
        return None
    m = ADDRESS.fullmatch(text)
    if not m:
        return None
    block = int(m.group(1))
    slots = [int(s) for s in m.group(2).split("-s")[1:]]
    if block >= BLOCKS or len(slots) > MAX_DEPTH - 1 or any(not 1 <= s <= SLOTS for s in slots):
        return None
    if block == 0 and slots:
        return None
    return (block, *slots)


def parse_place(text):
    """A place: any category but the core."""
    c = parse_category(text)
    if c is None or c == (0,):
        raise ValueError(f"{text!r} is not a place")
    return c


def address(category):
    return "b" + str(category[0]) + "".join(f"-s{s}" for s in category[1:])


def parse_open(addresses):
    out = set()
    for a in addresses:
        c = parse_category(a)
        if c is None:
            raise ValueError(f"{a!r} is not a category")
        out.add(c)
    return frozenset(out)


def is_open(category, open_set):
    """The core and the modes are open from install; anything else only when
    the open set names it (crates/pneuma-walks/src/check.rs, Open)."""
    return (len(category) == 1 and category[0] <= 6) or category in open_set


def modes_of(category):
    """The modes of a category's top block: a kind's are its ancestor's."""
    return BLOCK_MODES.get(category[0], ())


class Placed:
    """A place with its "also" entries: a default place, or one in force."""

    def __init__(self, place, also=()):
        self.place = tuple(place)
        self.also = [tuple(a) for a in also]

    @classmethod
    def read(cls, value):
        return cls(parse_place(value["place"]), [parse_place(a) for a in value["also"]])

    def json(self):
        return {"place": address(self.place), "also": [address(a) for a in self.also]}

    def __eq__(self, other):
        return isinstance(other, Placed) and (self.place, self.also) == (other.place, other.also)

    def __repr__(self):
        return f"Placed({self.json()})"


# ---------------------------------------------------------------------------
# 1. Parts, media types and the type list


def media_essence(text):
    """A declared media type's (type, subtype) in lowercase, or None when it
    is missing or malformed (section 1.2): the text before the first ";",
    less trailing spaces and tabs, must be exactly a type, "/" and a
    subtype, each RFC 6838's restricted name."""
    if text is None:
        return None
    head = text.split(";", 1)[0].rstrip(" \t")
    parts = head.split("/")
    if len(parts) != 2 or not all(NAME.fullmatch(p) for p in parts):
        return None
    return parts[0].lower(), parts[1].lower()


def parse_entry(entry):
    """("kind", name), ("wildcard", type), ("exact", (type, subtype)) or
    None for an entry that is none of these."""
    if entry in KIND_ENTRIES:
        return ("kind", entry)
    parts = entry.split("/")
    if len(parts) != 2 or not ENTRY_NAME.fullmatch(parts[0]):
        return None
    if parts[1] == "*":
        return ("wildcard", parts[0])
    if ENTRY_NAME.fullmatch(parts[1]):
        return ("exact", (parts[0], parts[1]))
    return None


def list_name(mode):
    """The place set's parameter that lists a mode's entries."""
    return mode.lower() + "_parts"


class PlaceError(ValueError):
    """A type list refused, with every problem: (code, mode, entry)."""

    def __init__(self, problems):
        for code, _, _ in problems:
            if code not in ERRORS:
                raise ValueError(f"{code!r} is not a place error")
        super().__init__("; ".join(f"{c}: {e!r} in {list_name(m)}" for c, m, e in problems))
        self.problems = problems


class TypeList:
    """Which declared parts give each mode (section 1.3). `types` maps a
    list's name, `<mode>_parts`, to its entries. Entries are read in block
    order of their modes, then in list order; each gives at most one
    problem, the first of: unknown-entry, repeated-entry, overlapping-entry."""

    def __init__(self, types):
        names = {list_name(m): m for m in MODES}
        for key in types:
            if key not in names:
                raise ValueError(f"{key!r} names no mode's list")
        self.kinds, self.wildcard, self.exact = {}, {}, {}
        seen = []
        problems = []
        for mode in MODES:
            for entry in types.get(list_name(mode), []):
                if not isinstance(entry, str):
                    raise ValueError(f"{entry!r} is not text")
                parsed = parse_entry(entry)
                if parsed is None:
                    problems.append(("unknown-entry", mode, entry))
                elif entry in seen:
                    problems.append(("repeated-entry", mode, entry))
                elif (parsed[0] == "exact" and parsed[1][0] in self.wildcard) or \
                        (parsed[0] == "wildcard" and any(t == parsed[1] for t, _ in self.exact)):
                    problems.append(("overlapping-entry", mode, entry))
                else:
                    {"kind": self.kinds, "wildcard": self.wildcard, "exact": self.exact}[parsed[0]][parsed[1]] = mode
                seen.append(entry)
        if problems:
            raise PlaceError(problems)


# ---------------------------------------------------------------------------
# 2. The default place


def _on(without, table):
    if without is not None and without not in table:
        raise ValueError(f"{without!r} is not one of {table}")
    return lambda rule: rule != without


def part_mode(part, types, on):
    """The mode one part gives, or None (section 2.1)."""
    kind = part["kind"]
    if kind not in PART_KINDS:
        raise ValueError(f"{kind!r} is not a part kind")
    media = part.get("media_type")
    if kind != "attachment" and (on("by-kind") or media is None):
        return types.kinds.get(kind)
    essence = media_essence(media)
    if essence is None:
        return None
    if on("media-exact") and essence in types.exact:
        return types.exact[essence]
    if on("media-wildcard") and essence[0] in types.wildcard:
        return types.wildcard[essence[0]]
    return None


def part_modes(parts, types, without=None):
    """The modes a record's parts give, in the order the parts first give
    them."""
    on = _on(without, TYPE_RULES)
    out = []
    for part in parts:
        m = part_mode(part, types, on)
        if m is not None and m not in out:
            out.append(m)
    return out


def default_place(parts, open_set, types, without=None):
    """The default place (section 2), as a Placed; None only without the
    fallback, for a record none of whose parts gives a mode."""
    on = _on(without, TYPE_RULES)
    ordered = part_modes(parts, types, without)
    if not ordered:
        return Placed((block_of(FALLBACK),)) if on("fallback") else None
    modes = set(ordered)
    holding = [b for b in range(1, BLOCKS)
               if (b <= 6 or on("open-blend")) and is_open((b,), open_set) and modes <= set(BLOCK_MODES[b])]
    pick = None
    if on("lowest-block"):
        pick = min(holding) if holding else None
    elif len(holding) == 1:
        pick = holding[0]
    if pick is not None:
        return Placed((pick,))
    first = min(modes, key=block_of) if on("first-in-block-order") else ordered[0]
    also = mode_list(modes - {first}) if on("also-entries") else []
    return Placed((block_of(first),), [(block_of(m),) for m in also])


# ---------------------------------------------------------------------------
# 3. Evidencing a mode


def evidences(placed, mode):
    """The mode is one of the place's modes, or of an "also" entry's: a
    kind's modes are its top block's (section 3)."""
    return mode in modes_of(placed.place) or any(mode in modes_of(a) for a in placed.also)


# ---------------------------------------------------------------------------
# 4. Unmet pairs and uncovered records


def counted_modes(placed, without=None):
    """(the place's modes, the record's modes for the counts): the place's,
    and each "also" entry's but those opposite one of the place's
    (section 4.1)."""
    on = _on(without, COUNT_RULES)
    own = set(modes_of(placed.place))
    extra = set()
    for a in placed.also:
        extra |= set(modes_of(a))
    extra -= own
    if on("opposite-left-out"):
        extra = {m for m in extra if opposite(m) not in own}
    return own, own | extra


def is_unmet(placed, open_set, without=None):
    """Its modes reach past its place's, some pair or trio holds them all,
    and none that does is open (section 4.2)."""
    on = _on(without, COUNT_RULES)
    own, modes = counted_modes(placed, without)
    if modes == own:
        return False
    holding = [b for b in BLENDS if modes <= set(BLOCK_MODES[b])]
    if on("held-by-some-blend") and not holding:
        return False
    if on("open-blend-meets") and any(is_open((b,), open_set) for b in holding):
        return False
    return True


def has_open_kind(category, open_set):
    """The category has a kind, one slot below it, that is open."""
    if len(category) >= MAX_DEPTH or category == (0,):
        return False
    return any(is_open(category + (s,), open_set) for s in range(1, SLOTS + 1))


def is_uncovered(placed, open_set, without=None):
    """It sits at a category with an open kind, or it is unmet
    (section 4.3)."""
    on = _on(without, COUNT_RULES)
    if on("unfit-kinds") and has_open_kind(placed.place, open_set):
        return True
    return on("unmet-is-uncovered") and is_unmet(placed, open_set, without)


def unmet_pairs(places, open_set, without=None):
    return sum(1 for p in places if is_unmet(p, open_set, without))


def uncovered(places, open_set, without=None):
    return sum(1 for p in places if is_uncovered(p, open_set, without))
