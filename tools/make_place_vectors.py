#!/usr/bin/env python3
"""Generate spikes/vectors/place/ from docs/contracts/place.md.

The contract is the source; tools/ref/place.py is its reference in Python,
standard library only. Before anything is written this script asserts the
design's lists (twelve pairs and eight trios, each without opposite modes),
that the place set's type list in rules/place.toml is the one the vectors
name as the draft and gives no default Motion or Measurements while every
open trio's pairs are open, that the lowest open block holding a record's
modes is always the smallest, and the contract's properties: the default
place never depends on the order of the parts, evidences every mode the
parts give and is open, and is unmet exactly when it falls back to a mode
for modes a pair or trio could hold; an "also" mode opposite the place
never makes a record unmet. It asserts that removing any type rule or count
rule changes some case, and that every error code is some case's.

    python3 tools/make_place_vectors.py           write the files
    python3 tools/make_place_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract: placement reads no CER
object, and its categories are the lattice's own.
"""

import itertools
import random
import re
import sys

from ref import ROOT, place, reason, run
from ref.cases import cells

ABOUT = "docs/contracts/place.md"
MODES = place.MODES


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def envelope(where, cases):
    return {"about": f"{ABOUT} {where}", "contract": "place", "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# The type lists the vectors use


def draft_types():
    """The place set's type list (rules/place.toml), as the vectors write a
    type list: each mode's list under its parameter's name, in block order."""
    rs = reason.parse_toml((ROOT / "rules" / "place.toml").read_text(encoding="utf-8"))
    cs = reason.compile_set(rs)
    out = {}
    for mode in MODES:
        name = place.list_name(mode)
        if name in cs.params:
            kind, enum, values = cs.params[name]
            require(kind == "enum" and enum == "part", f"{name} is an enum list over part")
            out[name] = list(values)
    lists = {name for name, value in cs.params.items() if value[0] == "enum" and name.endswith("_parts")}
    require(lists == set(out), f"rules/place.toml's lists {sorted(lists)} each name a mode")
    return out


DRAFT = draft_types()
# A synthetic list that reaches Motion and Measurements by exact entries, as
# design 12, item 11 asks whether a later version should.
SYNTH = dict(DRAFT, motion_parts=["application/gpx+xml"], measurements_parts=["text/csv"])
# One part that gives each mode under SYNTH.
GIVES = {
    "Text": {"kind": "text"},
    "Images": {"kind": "attachment", "media_type": "image/png"},
    "Sound": {"kind": "attachment", "media_type": "audio/ogg"},
    "Motion": {"kind": "attachment", "media_type": "application/gpx+xml"},
    "Measurements": {"kind": "attachment", "media_type": "text/csv"},
    "Actions": {"kind": "tool-use"},
}


def text(value):
    """A media type as the vectors carry it: printable ASCII as itself, any
    other text as a utf8_hex carrier."""
    if all(0x20 <= ord(c) <= 0x7e for c in value):
        return value
    return {"utf8_hex": value.encode("utf-8").hex(), "note": "not printable ASCII"}


def read_text(value):
    if isinstance(value, dict):
        return bytes.fromhex(value["utf8_hex"]).decode("utf-8")
    return value


def read_parts(parts):
    return [{"kind": p["kind"], **({"media_type": read_text(p["media_type"])} if "media_type" in p else {})}
            for p in parts]


def att(media):
    return {"kind": "attachment", "media_type": text(media)}


def json_placed(p):
    return None if p is None else p.json()


# ---------------------------------------------------------------------------
# defaults.json: parts and an open set to the default place


def default_case(name, parts, open_addrs, types):
    """A case with its default place and, for each type rule whose removal
    changes it, the place without that rule."""
    tl = place.TypeList(types)
    o = place.parse_open(open_addrs)
    ps = read_parts(parts)
    base = place.default_place(ps, o, tl)
    without = {}
    for rule in place.TYPE_RULES:
        other = place.default_place(ps, o, tl, rule)
        if other != base:
            without[rule] = json_placed(other)
    expect = base.json()
    if without:
        expect["without"] = without
    return {"name": name, "input": {"parts": parts, "open": list(open_addrs), "types": types}, "expect": expect}


def refused_case(name, types):
    try:
        place.TypeList(types)
    except place.PlaceError as err:
        problems = [{"problem": c, "list": place.list_name(m), "entry": e} for c, m, e in err.problems]
        return {"name": name, "input": {"types": types}, "expect": {"refused": problems}}
    raise Failed(f"{name}: the type list is accepted")


def every_blend():
    return [f"b{b}" for b in place.BLENDS]


def build_defaults():
    cases = []
    add = cases.append
    none = []
    # P1: each entry of the draft list alone.
    for name, part in (("text", {"kind": "text"}), ("tool-use", {"kind": "tool-use"}),
                       ("tool-result", {"kind": "tool-result"}), ("image", att("image/png")),
                       ("audio", att("audio/mpeg"))):
        add(default_case(f"P1-{name}", [part], none, DRAFT))
    # P2: a part named by its kind is never read by its media type.
    for name, part in (("tool-result-junit-xml", {"kind": "tool-result", "media_type": "application/xml"}),
                       ("tool-result-image", {"kind": "tool-result", "media_type": "image/png"}),
                       ("tool-result-audio", {"kind": "tool-result", "media_type": "audio/wav"}),
                       ("tool-result-text-plain", {"kind": "tool-result", "media_type": "text/plain"}),
                       ("tool-use-json", {"kind": "tool-use", "media_type": "application/json"}),
                       ("text-image", {"kind": "text", "media_type": "image/png"}),
                       ("text-malformed", {"kind": "text", "media_type": "not a type"})):
        add(default_case(f"P2-{name}", [part], none, DRAFT))
    add(default_case("P2-tool-call-with-image-output", [{"kind": "tool-use"},
                                                        {"kind": "tool-result", "media_type": "image/png"}],
                     none, DRAFT))
    # P3: an attachment whose type no entry lists, or with none, gives no
    # mode: alone it falls back to Text; beside another part it adds none.
    for name, media in (("pdf", "application/pdf"), ("text-plain", "text/plain"), ("video", "video/mp4"),
                        ("gpx", "application/gpx+xml"), ("csv", "text/csv")):
        add(default_case(f"P3-{name}-alone", [att(media)], none, DRAFT))
    add(default_case("P3-no-media-type", [{"kind": "attachment"}], none, DRAFT))
    add(default_case("P3-pdf-beside-tool-use", [{"kind": "tool-use"}, att("application/pdf")], none, DRAFT))
    add(default_case("P3-no-media-type-beside-image", [{"kind": "attachment"}, att("image/jpeg")], none, DRAFT))
    # P4: what a declared media type is.
    long_name = "x" * 127
    for name, media in (("upper", "IMAGE/PNG"), ("mixed-case", "Image/Png"), ("parameter", "image/png; name=x"),
                        ("space-before-parameter", "audio/ogg ; codecs=opus"),
                        ("parameter-no-space", "audio/ogg;codecs=opus"), ("trailing-space", "image/png  "),
                        ("trailing-tab", "image/png\t"), ("suffix", "image/svg+xml"),
                        ("symbols", "image/x.a!b#c$d&e^f_g-h"), ("digits", "audio/3gpp"),
                        ("subtype-127", "image/" + long_name), ("type-image-only", "image/*"),
                        ("leading-space", " image/png"), ("no-slash", "image"), ("empty-subtype", "image/"),
                        ("empty-type", "/png"), ("two-slashes", "image/png/x"), ("inner-space", "image/pn g"),
                        ("empty", ""), ("only-parameter", ";image/png"), ("subtype-128", "image/" + long_name + "x"),
                        ("type-starts-with-dash", "-image/png"), ("subtype-starts-with-plus", "image/+png"),
                        ("not-ascii", "imagé/png"), ("fullwidth-slash", "image／png"),
                        ("type-prefix", "imagex/png"), ("type-suffix", "ximage/png")):
        add(default_case(f"P4-{name}", [att(media)], none, DRAFT))
    # P5: several parts under Open::none(), the shipped form.
    T, U, R = {"kind": "text"}, {"kind": "tool-use"}, {"kind": "tool-result"}
    img, aud = att("image/png"), att("audio/wav")
    for name, parts in (("text-tool-use", [T, U]), ("tool-use-text", [U, T]), ("text-image", [T, img]),
                        ("image-audio-tool-use", [img, aud, U]), ("tool-use-audio-image", [U, aud, img]),
                        ("all-four", [T, img, aud, U]), ("all-four-reversed", [U, aud, img, T]),
                        ("text-twice", [T, T]), ("audio-tool-result-tool-use", [aud, R, U]),
                        ("text-sound", [T, aud]), ("sound-actions", [aud, U])):
        add(default_case(f"P5-{name}", parts, none, DRAFT))
    # P6: no part gives a mode.
    add(default_case("P6-no-parts", [], none, DRAFT))
    add(default_case("P6-only-unlisted", [att("application/pdf"), att("video/mp4")], none, DRAFT))
    add(default_case("P6-empty-list-text", [T], none, {}))
    add(default_case("P6-empty-list-every-kind", [T, U, R, img, aud], every_blend(), {}))
    # P7: every set of two or three modes, under every open set of the pairs
    # and trios that hold them, with every other pair and trio open too.
    for size in (2, 3):
        for modes in itertools.combinations(MODES, size):
            holding = [b for b in place.BLENDS if set(modes) <= set(place.BLOCK_MODES[b])]
            others = [f"b{b}" for b in place.BLENDS if b not in holding]
            label = "-".join(m.lower() for m in modes)
            parts = [GIVES[m] for m in modes]
            if not holding:
                add(default_case(f"P8-{label}-every-blend-open", parts, every_blend(), SYNTH))
                continue
            for n in range(len(holding) + 1):
                for chosen in itertools.combinations(holding, n):
                    opened = sorted(others + [f"b{b}" for b in chosen], key=lambda a: int(a[1:]))
                    tag = "-".join(str(b) for b in chosen) or "none"
                    add(default_case(f"P7-{label}-open-{tag}", parts, opened, SYNTH))
            # The holding blends alone, nothing else open.
            add(default_case(f"P7-{label}-only-holding-open", parts, [f"b{b}" for b in holding], SYNTH))
    # P8: four or more modes: no pair or trio holds them.
    for size in (4, 5, 6):
        for modes in itertools.combinations(MODES, size):
            label = "-".join(m.lower() for m in modes)
            add(default_case(f"P8-{label}-every-blend-open", [GIVES[m] for m in reversed(modes)],
                             every_blend(), SYNTH))
    # P9: kinds, and pairs or trios that do not hold the modes, change
    # nothing; a default is never a kind.
    add(default_case("P9-kind-open-not-its-pair", [T, U], ["b12-s3"], DRAFT))
    add(default_case("P9-kind-and-its-pair", [T, U], ["b12", "b12-s3", "b12-s3-s1"], DRAFT))
    add(default_case("P9-kind-of-the-mode", [T], ["b1-s2", "b1-s2-s4"], DRAFT))
    add(default_case("P9-pairs-of-each-mode", [T, U], ["b11", "b15", "b16", "b8", "b10", "b14"], DRAFT))
    add(default_case("P9-mode-beside-its-open-pair", [T], ["b12", "b20"], DRAFT))
    # P10: exact entries, under the synthetic list.
    for name, parts in (("gpx", [att("application/gpx+xml")]),
                        ("gpx-upper-with-parameter", [att("APPLICATION/GPX+XML; charset=utf-8")]),
                        ("csv", [att("text/csv")]), ("text-plain-unlisted", [att("text/plain")]),
                        ("csv-beside-text", [T, att("text/csv")]), ("image-wildcard", [img]),
                        ("motion-measurements-opposite", [att("application/gpx+xml"), att("text/csv")]),
                        ("tool-result-csv", [{"kind": "tool-result", "media_type": "text/csv"}])):
        add(default_case(f"P10-{name}", parts, none, SYNTH))
    add(default_case("P10-gpx-beside-text-open", [T, att("application/gpx+xml")], ["b18"], SYNTH))
    # P11: type lists refused, every problem listed.
    for name, types in (
            ("unknown-attachment", dict(DRAFT, actions_parts=["tool-use", "tool-result", "attachment"])),
            ("unknown-uppercase", dict(DRAFT, images_parts=["Image/*"])),
            ("unknown-no-subtype", dict(DRAFT, images_parts=["image"])),
            ("unknown-empty-subtype", dict(DRAFT, images_parts=["image/"])),
            ("unknown-any-type", dict(DRAFT, images_parts=["*/*"])),
            ("unknown-double-star", dict(DRAFT, images_parts=["image/**"])),
            ("unknown-empty", dict(DRAFT, text_parts=["text", ""])),
            ("unknown-space", dict(DRAFT, images_parts=[" image/*"])),
            ("unknown-parameter", dict(DRAFT, images_parts=["image/*;q=1"])),
            ("repeated-same-list", dict(DRAFT, text_parts=["text", "text"])),
            ("repeated-two-lists", dict(DRAFT, motion_parts=["audio/*"])),
            ("repeated-kind", dict(DRAFT, measurements_parts=["tool-result"])),
            ("overlapping-same-list", dict(DRAFT, images_parts=["image/*", "image/png"])),
            ("overlapping-wildcard-after-exact", dict(DRAFT, text_parts=["text", "image/svg+xml"])),
            ("overlapping-exact-after-wildcard", dict(DRAFT, measurements_parts=["audio/x-sensor"])),
            ("every-problem", {"text_parts": ["text", "Text", "text"], "images_parts": ["image/png", "image/*"],
                               "actions_parts": ["tool-use", "attachment", "image/png"]})):
        add(refused_case(f"P11-{name}", types))
    # P12: one record's parts in several orders, written out.
    for i, parts in enumerate(itertools.permutations([U, img, T])):
        add(default_case(f"P12-order-{i + 1}", list(parts), none, DRAFT))
    for i, parts in enumerate(itertools.permutations([U, img, T])):
        add(default_case(f"P12-open-order-{i + 1}", list(parts), ["b8", "b15", "b20"], DRAFT))
    return envelope("section 2", cases)


# ---------------------------------------------------------------------------
# evidences.json: a place and its "also" entries to the modes it evidences


def evidence_case(name, place_addr, also):
    p = place.Placed.read({"place": place_addr, "also": also})
    modes = [m for m in MODES if place.evidences(p, m)]
    return {"name": name, "input": {"place": place_addr, "also": also}, "expect": {"modes": modes}}


def build_evidences():
    cases = []
    add = cases.append
    for b, m in enumerate(MODES, 1):
        add(evidence_case(f"P13-{m.lower()}", f"b{b}", []))
    for b, ms in place.PAIRS.items():
        add(evidence_case(f"P14-pair-{b}", f"b{b}", []))
    for b, ms in place.TRIOS.items():
        add(evidence_case(f"P15-trio-{b}", f"b{b}", []))
    add(evidence_case("P16-text-also-actions", "b1", ["b6"]))
    add(evidence_case("P16-text-also-motion-opposite", "b1", ["b4"]))
    add(evidence_case("P16-images-also-sound-actions", "b2", ["b3", "b6"]))
    add(evidence_case("P16-also-repeats-the-place", "b1", ["b1"]))
    add(evidence_case("P17-kind-of-a-pair", "b12-s3", []))
    add(evidence_case("P17-kind-of-a-kind-of-a-trio", "b19-s2-s7", []))
    add(evidence_case("P17-kind-of-a-mode", "b5-s26", []))
    add(evidence_case("P18-also-a-pair", "b1", ["b7"]))
    add(evidence_case("P18-also-a-kind", "b1", ["b6-s4"]))
    add(evidence_case("P18-also-a-kind-of-a-trio", "b4", ["b26-s1-s1"]))
    add(evidence_case("P19-every-mode", "b19", ["b4", "b5", "b6"]))
    add(evidence_case("P19-every-mode-by-two-trios", "b19", ["b26"]))
    return envelope("section 3", cases)


# ---------------------------------------------------------------------------
# counts.json: places in force and an open set to the two counts


def count_case(name, records, open_addrs):
    places = [place.Placed.read(r) for r in records]
    o = place.parse_open(open_addrs)

    def result(without=None):
        return {"unmet": [place.is_unmet(p, o, without) for p in places],
                "uncovered": [place.is_uncovered(p, o, without) for p in places],
                "unmet_pair_count": str(place.unmet_pairs(places, o, without)),
                "uncovered_count": str(place.uncovered(places, o, without))}

    expect = result()
    without = {}
    for rule in place.COUNT_RULES:
        other = result(rule)
        if other != expect:
            without[rule] = other
    if without:
        expect["without"] = without
    return {"name": name, "input": {"places": records, "open": list(open_addrs)}, "expect": expect}


def rec(p, *also):
    return {"place": p, "also": list(also)}


def every_category_open():
    """Every pair and trio, and one kind of each block."""
    return every_blend() + [f"b{b}-s1" for b in range(1, place.BLOCKS)]


def build_counts():
    cases = []
    add = cases.append
    add(count_case("P20-one-mode", [rec("b1"), rec("b6")], []))
    add(count_case("P20-one-mode-every-blend-open", [rec("b1"), rec("b6")], every_blend()))
    add(count_case("P21-text-also-actions-none-open", [rec("b1", "b6")], []))
    for b in (12, 20, 22, 15, 11):
        add(count_case(f"P21-text-also-actions-open-{b}", [rec("b1", "b6")], [f"b{b}"]))
    # P22: every place block, with each mode opposite one of its modes.
    opposite = []
    for b in range(1, place.BLOCKS):
        own = place.BLOCK_MODES[b]
        for m in MODES:
            if m not in own and place.opposite(m) in own:
                opposite.append(rec(f"b{b}", f"b{place.block_of(m)}"))
    require(len(opposite) == 6 * 1 + 12 * 2 + 8 * 3, f"{len(opposite)} opposite records")
    add(count_case("P22-every-opposite-none-open", opposite, []))
    add(count_case("P22-every-opposite-all-open", opposite, every_blend()))
    add(count_case("P22-opposite-kind-also", [rec("b1", "b4-s2"), rec("b12-s1", "b3-s1-s1")], []))
    add(count_case("P23-opposite-beside-another-none-open", [rec("b1", "b4", "b2")], []))
    add(count_case("P23-opposite-beside-another-pair-open", [rec("b1", "b4", "b2")], ["b15"]))
    add(count_case("P23-opposite-beside-another-pair-with-the-opposite-open", [rec("b1", "b4", "b2")],
                   ["b17", "b13"]))
    add(count_case("P24-two-also-none-open", [rec("b1", "b2", "b6")], []))
    add(count_case("P24-two-also-both-pairs-open", [rec("b1", "b2", "b6")], ["b15", "b12"]))
    add(count_case("P24-two-also-trio-open", [rec("b1", "b2", "b6")], ["b20"]))
    add(count_case("P25-also-modes-opposite-each-other", [rec("b1", "b2", "b5")], []))
    add(count_case("P25-also-modes-opposite-each-other-all-open", [rec("b1", "b2", "b5")], every_blend()))
    add(count_case("P26-pair-also-mode-none-open", [rec("b12", "b2")], []))
    add(count_case("P26-pair-also-mode-trio-open", [rec("b12", "b2")], ["b20"]))
    add(count_case("P26-pair-also-kind", [rec("b12", "b2-s1")], ["b15", "b8"]))
    add(count_case("P26-trio-also-every-other-mode", [rec("b20", "b3", "b4", "b5")], []))
    add(count_case("P27-kind-place", [rec("b1-s3", "b6")], []))
    add(count_case("P27-kind-place-pair-open", [rec("b1-s3", "b6")], ["b12"]))
    add(count_case("P27-kind-of-kind-place", [rec("b12-s3-s5", "b2")], ["b12", "b12-s3"]))
    for name, record, opened in (("open-kind-of-the-place", rec("b1"), ["b1-s3"]),
                                 ("in-the-open-kind", rec("b1-s3"), ["b1-s3"]),
                                 ("open-kind-of-its-kind", rec("b1-s3"), ["b1-s3-s2"]),
                                 ("grandchild-only", rec("b1"), ["b1-s3-s2"]),
                                 ("kind-of-another-category", rec("b1"), ["b2-s1", "b12-s1"]),
                                 ("pair-with-open-kind", rec("b12"), ["b12", "b12-s26"]),
                                 ("deepest-kind", rec("b12-s3-s5"), ["b12-s3-s5"]),
                                 ("kind-of-an-also-entry", rec("b1", "b2"), ["b15", "b2-s1"])):
        add(count_case(f"P28-{name}", [record], opened))
    add(count_case("P29-unmet-and-unfit", [rec("b1", "b6")], ["b1-s1"]))
    several = [rec("b1", "b6"), rec("b2"), rec("b3", "b6"), rec("b1-s3"), rec("b12", "b2"), rec("b4", "b1")]
    add(count_case("P30-several", several, ["b1-s3-s1", "b15"]))
    add(count_case("P30-several-reversed", list(reversed(several)), ["b1-s3-s1", "b15"]))
    add(count_case("P31-no-records", [], every_category_open()))
    add(count_case("P32-also-inside-the-place", [rec("b12", "b1"), rec("b12", "b6", "b12"), rec("b1", "b1")], []))
    add(count_case("P33-also-a-pair-none-open", [rec("b1", "b7")], []))
    add(count_case("P33-also-a-pair-trio-open", [rec("b1", "b7")], ["b19"]))
    add(count_case("P33-also-a-trio", [rec("b1", "b26")], []))
    # P34: the P5 defaults, counted as shipped calls count them.
    defaults = {c["name"]: c for c in build_defaults()["cases"]}
    shipped = [{"place": defaults[n]["expect"]["place"], "also": defaults[n]["expect"]["also"]}
               for n in ("P5-text-tool-use", "P5-text-image", "P5-image-audio-tool-use", "P5-all-four",
                         "P5-text-twice", "P5-sound-actions")]
    add(count_case("P34-defaults-under-none", shipped, []))
    return envelope("section 4", cases)


# ---------------------------------------------------------------------------
# Claims and properties, over everything built


def claims():
    """The design's lists (design 3) and the claims the contract quotes."""
    pairs = set(frozenset(ms) for ms in place.PAIRS.values())
    adjacent = set(frozenset(p) for p in itertools.combinations(MODES, 2) if place.opposite(p[0]) != p[1])
    require(len(place.PAIRS) == 12 and pairs == adjacent, "the twelve pairs are every two modes not opposite")
    trios = set(frozenset(ms) for ms in place.TRIOS.values())
    one_each = set(frozenset(t) for t in itertools.product(*[(m, place.opposite(m)) for m in MODES[:3]]))
    require(len(place.TRIOS) == 8 and trios == one_each, "the eight trios hold one mode from each opposite pair")
    require([place.opposite(m) for m in MODES] == ["Motion", "Measurements", "Actions", "Text", "Images", "Sound"],
            "mode b is opposite mode b + 3")
    require(all(place.opposite(m) not in ms for ms in place.BLOCK_MODES.values() for m in ms),
            "no pair or trio holds two opposite modes")
    require(max(place.PAIRS) < min(place.TRIOS) and max(range(1, 7)) < min(place.PAIRS),
            "block order puts the modes, then every pair, then every trio")


def smallest_is_lowest():
    """The lowest open block holding a set of modes is always the smallest,
    over every set and every open set of the blocks that hold it."""
    for size in range(1, 4):
        for modes in itertools.combinations(MODES, size):
            holding = [b for b in range(1, place.BLOCKS) if set(modes) <= set(place.BLOCK_MODES[b])]
            for n in range(len(holding) + 1):
                for opened in itertools.combinations(holding, n):
                    cands = [b for b in holding if b <= 6 or b in opened]
                    if cands:
                        smallest = min(cands, key=lambda b: (len(place.BLOCK_MODES[b]), b))
                        require(smallest == min(cands), f"{modes} under {opened}: smallest {smallest}")


def draft_reaches_four_modes():
    """Under the draft list, a default evidences only Text, Images, Sound
    and Actions whenever every open trio's three pairs are open (design 8),
    and the blocks it can reach are those of the contract's claim."""
    tl = place.TypeList(DRAFT)
    four = ("Text", "Images", "Sound", "Actions")
    reached = set()
    for size in range(1, 5):
        for modes in itertools.combinations(four, size):
            parts = [GIVES[m] for m in modes]
            holding = [b for b in place.BLENDS if set(modes) <= set(place.BLOCK_MODES[b])]
            for n in range(len(holding) + 1):
                for opened in itertools.combinations(holding, n):
                    o = set(opened)
                    # Design 8: a trio opens only after its three pairs.
                    for t in [b for b in opened if b in place.TRIOS]:
                        o |= {p for p, ms in place.PAIRS.items() if set(ms) <= set(place.TRIOS[t])}
                    d = place.default_place(parts, frozenset((b,) for b in o), tl)
                    got = [m for m in MODES if place.evidences(d, m)]
                    require(set(got) == set(modes), f"{modes} under {sorted(o)} evidences {got}")
                    reached.add(d.place[0])
    require(sorted(reached) == [1, 2, 3, 6, 7, 8, 11, 12, 15, 19, 20], f"the draft reaches {sorted(reached)}")
    for kind in place.PART_KINDS:
        for media in (None, "image/png", "audio/x", "application/gpx+xml", "text/csv", "video/mp4"):
            part = {"kind": kind, **({} if media is None else {"media_type": media})}
            require(place.part_modes([part], tl) in ([], ["Text"], ["Images"], ["Sound"], ["Actions"]),
                    f"the draft gives {part} a mode it should not")


def properties(defaults, counts):
    """The contract's properties (section 5), over the vectors and over
    seeded random records."""
    rng = random.Random(20261207)
    for case in defaults["cases"]:
        if "refused" in case["expect"]:
            continue
        i = case["input"]
        tl, o, parts = place.TypeList(i["types"]), place.parse_open(i["open"]), read_parts(i["parts"])
        base = place.default_place(parts, o, tl)
        orders = itertools.permutations(parts) if len(parts) <= 8 else (rng.sample(parts, len(parts))
                                                                         for _ in range(200))
        for order in orders:
            require(place.default_place(list(order), o, tl) == base, f"{case['name']}: the order of the parts")
        given = place.part_modes(parts, tl)
        require(all(place.evidences(base, m) for m in given), f"{case['name']}: a given mode not evidenced")
        require(place.is_open(base.place, o), f"{case['name']}: the default place is not open")
        require(all(len(a) == 1 and a[0] <= 6 and a != base.place for a in base.also), f"{case['name']}: also")
        if not o:
            require(base.place[0] <= 6, f"{case['name']}: under Open::none() a default is a mode")
        if given and not any(place.opposite(m) in given for m in given):
            unmet = place.is_unmet(base, o)
            require(unmet == (len(given) >= 2 and base.place[0] <= 6), f"{case['name']}: unmet {unmet}")
    pool = [(b,) for b in range(1, place.BLOCKS)] + [(12, 3), (1, 2, 5), (19, 1)]
    for _ in range(2000):
        p = place.Placed(rng.choice(pool), rng.sample(pool, rng.randint(0, 3)))
        o = frozenset(rng.sample([(b,) for b in place.BLENDS] + [(1, 1), (12, 3)], rng.randint(0, 8)))
        own = set(place.modes_of(p.place))
        opp = [(place.block_of(place.opposite(m)),) for m in own]
        q = place.Placed(p.place, p.also + [rng.choice(opp)])
        require(place.is_unmet(q, o) == place.is_unmet(p, o), f"{p} adding an opposite also mode")
        require(not place.is_unmet(p, o) or place.is_uncovered(p, o), f"{p} unmet but not uncovered")
    for case in counts["cases"]:
        i = case["input"]
        places = [place.Placed.read(r) for r in i["places"]]
        o = place.parse_open(i["open"])
        for _ in range(8):
            shuffled = rng.sample(places, len(places))
            require(place.unmet_pairs(shuffled, o) == place.unmet_pairs(places, o)
                    and place.uncovered(shuffled, o) == place.uncovered(places, o), f"{case['name']}: order")


def removal(files):
    """Removing any one type rule or count rule changes some case."""
    for rule in place.TYPE_RULES:
        require(any(rule in c["expect"].get("without", {}) for c in files["defaults.json"]["cases"]),
                f"removing type rule {rule} changes no case")
    for rule in place.COUNT_RULES:
        require(any(rule in c["expect"].get("without", {}) for c in files["counts.json"]["cases"]),
                f"removing count rule {rule} changes no case")


def errors(files):
    seen = {p["problem"] for c in files["defaults.json"]["cases"] for p in c["expect"].get("refused", [])}
    require(seen == set(place.ERRORS), f"error codes no case gives: {set(place.ERRORS) - seen}")


# ---------------------------------------------------------------------------
# What the contract's tables say


def table_rows(markdown, first):
    """The rows of the first table whose header's first cell is first."""
    lines = markdown.splitlines()
    for i, line in enumerate(lines):
        if line.lstrip().startswith("|") and cells(line)[0] == first:
            rows = []
            for row in lines[i + 2:]:
                if not row.lstrip().startswith("|"):
                    break
                rows.append(cells(row))
            return rows
    return None


def code(cell):
    m = re.fullmatch(r"`([^`]+)`", cell)
    return m.group(1) if m else None


SEAMS = {"TypeRule::ALL": ("default_place_without",), "CountRule::ALL": ("is_unmet_without", "is_uncovered_without")}


def contract_problems(markdown, files):
    out = []
    every = {c["name"]: c for f in files.values() for c in f["cases"]}
    rows = table_rows(markdown, "Part kind")
    if rows is None:
        out.append("no table headed Part kind (section 1.1)")
    elif [code(r[0]) for r in rows] != list(place.PART_KINDS):
        out.append(f"section 1.1 lists {[code(r[0]) for r in rows]}; the part kinds are {list(place.PART_KINDS)}")
    rows = table_rows(markdown, "Part")
    if rows is None:
        out.append("no table headed Part")
    else:
        parts = [code(r[0]) for r in rows]
        if parts != list(place.TYPE_RULES + place.COUNT_RULES):
            out.append(f"the Part table lists {parts}; the reference's parts are "
                       f"{list(place.TYPE_RULES + place.COUNT_RULES)}")
        for r in rows:
            part, enum, seam = code(r[0]), code(r[1]), code(r[2])
            case = every.get(code(r[3])) if len(r) > 3 else None
            want = "TypeRule::ALL" if part in place.TYPE_RULES else "CountRule::ALL"
            if enum != want or seam not in SEAMS[want]:
                out.append(f"the Part table's {part}: {enum} and {seam}, not {want} and one of {SEAMS[want]}")
            if case is None or part not in case["expect"].get("without", {}):
                out.append(f"the Part table's {part}: removing it does not change {r[3] if len(r) > 3 else '?'}")
    rows = table_rows(markdown, "Code")
    if rows is None:
        out.append("no table headed Code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(place.ERRORS):
            out.append(f"the Code table lists {got}; the reference's ERRORS is {list(place.ERRORS)}")
        for r in rows:
            c = every.get(code(r[2])) if len(r) > 2 else None
            if c is None or code(r[0]) not in [p["problem"] for p in c["expect"].get("refused", [])]:
                out.append(f"the Code table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    return out


def build():
    try:
        claims()
        smallest_is_lowest()
        draft_reaches_four_modes()
        files = {"defaults.json": build_defaults(), "evidences.json": build_evidences(),
                 "counts.json": build_counts()}
        properties(files["defaults.json"], files["counts.json"])
        removal(files)
        errors(files)
        return files
    except Failed as err:
        raise SystemExit(f"place: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "place", build, contract_checks=contract_problems))
