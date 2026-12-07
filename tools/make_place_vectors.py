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
rule changes some case, and that every error code is some case's. For the
overlap bands it asserts that sibling order never changes the result, that
"same as" is mutual and never beside "refinement of" for one sibling, that
the "same as" pair holds no other band, and that removing any band rule
changes some case.

    python3 tools/make_place_vectors.py           write the files
    python3 tools/make_place_vectors.py --check   fail if a fresh run differs

There are no checks against CER for this contract: placement reads no CER
object, and its categories are the lattice's own.
"""

import itertools
import random
import re
import sys
from fractions import Fraction

from ref import ROOT, place, reason, run
from ref.cases import cells

ABOUT = "docs/contracts/place.md"
MODES = place.MODES
# Counts beyond the envelope's: a candidate's count and a cover's two
# (section 5.1; "Conformance").
DECIMALS = ("c", "size")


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
            ("unknown-repeated", dict(DRAFT, text_parts=["text", "x", "x"])),
            ("overlapping-repeated", dict(DRAFT, images_parts=["image/*", "image/png", "image/png"])),
            ("every-problem", {"text_parts": ["text", "Text", "text"], "images_parts": ["image/png", "image/*"],
                               "actions_parts": ["tool-use", "attachment", "image/png"]})):
        add(refused_case(f"P11-{name}", types))
    # Each entry gives only the first problem that applies (section 1.3):
    # an unknown entry stays unknown when it repeats, and a repeat of a
    # refused entry is still a repeat.
    codes = {c["name"]: [r["problem"] for r in c["expect"]["refused"]] for c in cases if c["name"].startswith("P11")}
    require(codes["P11-unknown-repeated"] == ["unknown-entry", "unknown-entry"], "P11-unknown-repeated")
    require(codes["P11-overlapping-repeated"] == ["overlapping-entry", "repeated-entry"], "P11-overlapping-repeated")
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
# bands.json: a candidate's count and its covers to the bands that hold

U64 = place.COUNT_MAX


def cov(size, shared):
    """A cover as the vectors write it: |X| and |C n X|, decimal strings."""
    return {"size": str(size), "shared_with_c": str(shared)}


def read_cover(value):
    return decimal(value["size"]), decimal(value["shared_with_c"])


def decimal(text):
    require(isinstance(text, str) and re.fullmatch(r"0|[1-9][0-9]*", text) is not None, f"{text!r} is a count")
    return int(text)


def band_json(band):
    name, sibling = band
    return {"band": name} if sibling is None else {"band": name, "sibling": sibling}


def band_input(i):
    """A bands case's input as the reference reads it."""
    return decimal(i["c"]), read_cover(i["parent"]), [read_cover(s) for s in i["siblings"]]


def band_case(name, c, parent, siblings, records=None):
    """A case with the bands that hold and, for each band rule whose removal
    changes them, the bands then; or the refusal."""
    covers = {"c": str(c), "parent": cov(*parent), "siblings": [cov(*s) for s in siblings]}
    if records is not None:
        covers["records"] = records
    try:
        base = place.bands(c, parent, siblings)
    except place.BandError as err:
        for rule in place.BAND_RULES:
            try:
                place.bands(c, parent, siblings, rule)
                raise Failed(f"{name}: without {rule} the refusal goes")
            except place.BandError as other:
                require(other.code == err.code, f"{name}: without {rule}, {other.code}")
        return {"name": name, "input": covers, "error": err.code}
    expect = {"bands": [band_json(b) for b in base]}
    without = {}
    for rule in place.BAND_RULES:
        other = place.bands(c, parent, siblings, rule)
        if other != base:
            without[rule] = {"bands": [band_json(b) for b in other]}
    if without:
        expect["without"] = without
    return {"name": name, "input": covers, "expect": expect}


def records(prefix, first, last):
    """Synthetic record ids, <prefix><first> to <prefix><last>."""
    return [f"{prefix}{n}" for n in range(first, last + 1)]


def from_sets(candidate, parent, siblings):
    """The counts of section 5.1 from record sets: |C|, then |X| and
    |C n X| for the parent and each sibling."""
    c = set(candidate)
    require(len(c) == len(candidate) and all(len(set(x)) == len(x) for x in [parent, *siblings]),
            "a record set repeats a record")
    return len(c), (len(parent), len(c & set(parent))), [(len(x), len(c & set(x))) for x in siblings]


def set_case(name, candidate, parent, siblings):
    c, p, sibs = from_sets(candidate, parent, siblings)
    return band_case(name, c, p, sibs, {"candidate": candidate, "parent": parent, "siblings": siblings})


# Design 10's "Bills" beside "Invoices", as synthetic record sets: Text
# holds fifty records; the kind Invoices cites ten of them, a candidate
# Bills cites ten that share nine with Invoices, and a third kind, Recipes,
# cites eight others.
TEXT = records("r", 1, 50)
INVOICES = records("r", 1, 10)
BILLS = records("r", 2, 11)
RECIPES = records("r", 31, 38)


def build_bands():
    cases = []
    add = cases.append
    big = (100, 10)

    def partial(c):
        """A sibling that shares half of C's records: no band names it, and
        C is not exclusive of it."""
        return (c, c // 2)

    # P35: same as the parent, at 4/5 exactly, one record short and one over.
    for name, size, shared in (("four-fifths", 10, 8), ("one-short", 10, 7), ("one-over", 10, 9),
                               ("all", 10, 10), ("seven-at-six", 7, 6), ("seven-at-five", 7, 5),
                               ("thirteen-at-eleven", 13, 11), ("thirteen-at-ten", 13, 10)):
        add(band_case(f"P35-parent-{name}", shared, (size, shared), [partial(shared)]))
    add(band_case("P35-parent-four-fifths-no-siblings", 8, (10, 8), []))
    add(band_case("P35-parent-candidate-not-inside", 12, (10, 8), [partial(12)]))
    # P36: same as X, at each boundary of either share.
    for name, c, x, s in (("four-fifths-both", 10, 10, 8), ("one-over-both", 10, 10, 9),
                          ("all-both", 10, 10, 10), ("candidate-side-one-short", 11, 10, 8),
                          ("sibling-side-one-short", 10, 11, 8), ("seven-at-six", 7, 7, 6),
                          ("seven-at-five", 7, 7, 5), ("candidate-smaller", 8, 10, 8)):
        add(band_case(f"P36-{name}", c, (100, c), [(x, s)]))
    # P37: a refinement of X, and where it stops.
    for name, c, x, s in (("candidate-at-four-fifths", 10, 11, 8), ("candidate-inside", 10, 40, 10),
                          ("candidate-at-four-fifths-large-sibling", 10, 40, 8),
                          ("candidate-one-short", 10, 40, 7), ("sibling-at-four-fifths", 8, 10, 8),
                          ("sibling-one-short", 8, 11, 8)):
        add(band_case(f"P37-{name}", c, (100, c), [(x, s)]))
    # P38: mutually exclusive, at 1/5 of the smaller, one under and one over.
    for name, c, sibs in (("candidate-smaller-one-fifth", 10, [(20, 2)]),
                          ("candidate-smaller-one-under", 10, [(20, 1)]),
                          ("candidate-smaller-one-over", 10, [(20, 3)]),
                          ("sibling-smaller-one-fifth", 20, [(10, 2)]),
                          ("sibling-smaller-one-over", 20, [(10, 3)]),
                          ("nine-at-one", 9, [(30, 1)]), ("nine-at-two", 9, [(30, 2)]),
                          ("equal-one-fifth", 10, [(10, 2)]), ("disjoint", 10, [(10, 0)]),
                          ("every-sibling", 10, [(20, 2), (15, 1), (30, 0)]),
                          ("one-of-three-over", 10, [(20, 2), (15, 3), (30, 0)]),
                          ("no-siblings", 10, []), ("empty-sibling", 10, [(0, 0)])):
        add(band_case(f"P38-{name}", c, (100, c), sibs))
    # P39: two siblings that both hold, and the parent beside a sibling.
    for name, parent, sibs in (("two-same-as", big, [(10, 9), (11, 9)]),
                               ("same-as-and-refinement", big, [(10, 9), (20, 9)]),
                               ("two-refinements", big, [(20, 9), (30, 10)]),
                               ("parent-and-same-as", (12, 10), [(10, 9)]),
                               ("parent-and-refinement", (12, 10), [(20, 9)]),
                               ("parent-and-exclusive", (12, 10), [(20, 2)])):
        add(band_case(f"P39-{name}", 10, parent, sibs))
    # P40: a sibling lying inside C, but not the other way round.
    for name, c, sibs in (("four-fifths-of-the-sibling", 11, [(10, 8)]), ("whole-sibling", 20, [(5, 5)]),
                          ("beside-same-as", 10, [(10, 9), (2, 2)]),
                          ("beside-exclusive", 20, [(30, 2), (5, 5)])):
        add(band_case(f"P40-{name}", c, (100, c), sibs))
    # P41: the "same as" pair, from record sets, each as the candidate.
    add(set_case("P41-bills-beside-invoices", BILLS, TEXT, [RECIPES, INVOICES]))
    add(set_case("P41-invoices-beside-bills", INVOICES, TEXT, [BILLS, RECIPES]))
    add(set_case("P41-four-of-five-each-way", records("r", 2, 6), TEXT, [records("r", 1, 5)]))
    # P42: an empty candidate.
    add(band_case("P42-empty-candidate", 0, (10, 0), [(5, 0)]))
    add(band_case("P42-empty-candidate-alone", 0, (0, 0), []))
    # P43: an empty parent or sibling.
    add(band_case("P43-empty-parent", 5, (0, 0), []))
    add(band_case("P43-empty-sibling", 5, (10, 5), [(0, 0)]))
    # P44: the largest counts, where 5 x a count overflows 64 bits.
    four_fifths, fifth = U64 // 5 * 4, U64 // 5
    add(band_case("P44-largest-all", U64, (U64, U64), [(U64, U64)]))
    add(band_case("P44-largest-parent-four-fifths", U64, (U64, four_fifths), []))
    add(band_case("P44-largest-parent-one-short", U64, (U64, four_fifths - 1), []))
    add(band_case("P44-largest-one-fifth", U64, (U64, 0), [(U64, fifth)]))
    add(band_case("P44-largest-one-over", U64, (U64, 0), [(U64, fifth + 1)]))
    # P45: counts no sets can have.
    for name, c, parent, sibs in (("parent-above-size", 5, (3, 4), []),
                                  ("sibling-above-size", 5, (10, 5), [(2, 3)]),
                                  ("parent-above-candidate", 5, (10, 6), []),
                                  ("sibling-above-candidate", 5, (10, 5), [(10, 6)]),
                                  ("both", 5, (10, 5), [(10, 6), (2, 3)]),
                                  ("both-reversed", 5, (10, 5), [(2, 3), (10, 6)]),
                                  ("largest-above-size", U64, (U64, U64), [(U64 - 1, U64)]),
                                  ("empty-candidate-shares", 0, (10, 1), [])):
        add(band_case(f"P45-{name}", c, parent, sibs))
    # P46: several siblings, in two orders.
    several = [(10, 9), (20, 9), (2, 2), (10, 5), (0, 0)]
    add(band_case("P46-several", 10, big, several))
    add(band_case("P46-several-reversed", 10, big, list(reversed(several))))
    return envelope("section 5", cases)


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
    """The contract's properties (section 6), over the vectors and over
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


def permuted(result, order):
    """A result read for the siblings in `order`: order[j] is the original
    index of the sibling now at j."""
    back = {old: new for new, old in enumerate(order)}
    out = [(name, None if i is None else back[i]) for name, i in result]
    return sorted(out, key=lambda b: (place.BANDS.index(b[0]), -1 if b[1] is None else b[1]))


def band_outcome(c, parent, siblings, without=None):
    try:
        return place.bands(c, parent, siblings, without)
    except place.BandError as err:
        return err.code


def band_properties(bands_file):
    """Section 6's band properties, over every case and over seeded random
    covers: sibling order never changes the result; the result is in band
    order, then sibling order, once each; "same as" and "refinement of"
    never name one sibling, nor stand beside "exclusive"; "same as" is
    mutual; an empty candidate holds no band."""
    rng = random.Random(20261207)

    def check(c, parent, sibs, where):
        base = band_outcome(c, parent, sibs)
        orders = (itertools.permutations(range(len(sibs))) if len(sibs) <= 6
                  else (rng.sample(range(len(sibs)), len(sibs)) for _ in range(200)))
        for order in orders:
            got = band_outcome(c, parent, [sibs[i] for i in order])
            want = base if isinstance(base, str) else permuted(base, order)
            require(got == want, f"{where}: siblings in the order {order}")
        if isinstance(base, str):
            return
        keys = [(place.BANDS.index(n), -1 if i is None else i) for n, i in base]
        require(keys == sorted(set(keys)), f"{where}: the result's order {base}")
        named = [i for n, i in base if i is not None]
        require(len(named) == len(set(named)), f"{where}: one sibling named twice")
        require(not (named and ("exclusive", None) in base), f"{where}: exclusive beside a sibling's band")
        require(c > 0 or base == [], f"{where}: an empty candidate holds a band")
        for i, (x, s) in enumerate(sibs):
            mirror = band_outcome(x, (1, 0), [(c, s)])
            require((("same-as", i) in base) == (("same-as", 0) in mirror), f"{where}: same as is not mutual")

    for case in bands_file["cases"]:
        check(*band_input(case["input"]), case["name"])
    for _ in range(2000):
        c = rng.choice([0, 1, 2, 5, 7, 10, 11, 13, 40, rng.randint(0, 60)])
        sibs = []
        for _ in range(rng.randint(0, 5)):
            x = rng.randint(0, 60)
            sibs.append((x, rng.randint(0, min(x, c))))
        p = rng.randint(0, 60)
        check(c, (p, rng.randint(0, min(p, c))), sibs, f"random {c} {sibs}")


def band_claims():
    """Design 8: the bands compare whole counts, never decimals. For every
    count from 1 to 60 and every shared count up to it, the whole-count
    comparisons are the fractions they stand for."""
    for size in range(1, 61):
        for shared in range(size + 1):
            require(place.lies_in(size, shared) == (Fraction(shared, size) >= Fraction(4, 5)),
                    f"4/5 of {size} at {shared}")
            for other in range(size, 61):
                # size is the smaller count.
                require(place.apart(size, other, shared) == (Fraction(shared, size) <= Fraction(1, 5)),
                        f"1/5 of {size} at {shared}")
                require(place.apart(other, size, shared) == (Fraction(shared, size) <= Fraction(1, 5)),
                        f"1/5 of {size} at {shared}, the sibling the smaller")


def same_as_pair(bands_file):
    """Foundation 5.4: the "same as" pair covers each other at 4/5 or more,
    and "same as" is the only band that holds for it."""
    for case in bands_file["cases"]:
        if case["name"].startswith("P41-"):
            got = case["expect"]["bands"]
            require(len(got) == 1 and got[0]["band"] == "same-as", f"{case['name']}: {got}")


def removal(files):
    """Removing any one type rule or count rule changes some case."""
    for rule in place.TYPE_RULES:
        require(any(rule in c["expect"].get("without", {}) for c in files["defaults.json"]["cases"]),
                f"removing type rule {rule} changes no case")
    for rule in place.COUNT_RULES:
        require(any(rule in c["expect"].get("without", {}) for c in files["counts.json"]["cases"]),
                f"removing count rule {rule} changes no case")
    for rule in place.BAND_RULES:
        require(any(rule in c.get("expect", {}).get("without", {}) for c in files["bands.json"]["cases"]),
                f"removing band rule {rule} changes no case")


def errors(files):
    seen = {p["problem"] for c in files["defaults.json"]["cases"] for p in c["expect"].get("refused", [])}
    require(seen == set(place.ERRORS), f"error codes no case gives: {set(place.ERRORS) - seen}")
    seen = {c["error"] for c in files["bands.json"]["cases"] if "error" in c}
    require(seen == set(place.BAND_ERRORS), f"band errors no case gives: {set(place.BAND_ERRORS) - seen}")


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


SEAMS = {"TypeRule::ALL": ("default_place_without",), "CountRule::ALL": ("is_unmet_without", "is_uncovered_without"),
         "BandRule::ALL": ("bands_without",)}


def rule_list(part):
    """The ALL list a rule-like part belongs to."""
    if part in place.TYPE_RULES:
        return "TypeRule::ALL"
    if part in place.COUNT_RULES:
        return "CountRule::ALL"
    return "BandRule::ALL"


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
        every_part = list(place.TYPE_RULES + place.COUNT_RULES + place.BAND_RULES)
        if parts != every_part:
            out.append(f"the Part table lists {parts}; the reference's parts are {every_part}")
        for r in rows:
            part, enum, seam = code(r[0]), code(r[1]), code(r[2])
            case = every.get(code(r[3])) if len(r) > 3 else None
            want = rule_list(part)
            if enum != want or seam not in SEAMS[want]:
                out.append(f"the Part table's {part}: {enum} and {seam}, not {want} and one of {SEAMS[want]}")
            if case is None or part not in case.get("expect", {}).get("without", {}):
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
            if c is None or code(r[0]) not in [p["problem"] for p in c.get("expect", {}).get("refused", [])]:
                out.append(f"the Code table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    rows = table_rows(markdown, "Band error")
    if rows is None:
        out.append("no table headed Band error")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(place.BAND_ERRORS):
            out.append(f"the Band error table lists {got}; the reference's BAND_ERRORS is {list(place.BAND_ERRORS)}")
        for r in rows:
            c = every.get(code(r[2])) if len(r) > 2 else None
            if c is None or c.get("error") != code(r[0]):
                out.append(f"the Band error table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    rows = table_rows(markdown, "Band")
    if rows is None:
        out.append("no table headed Band")
    elif [code(r[0]) for r in rows] != list(place.BANDS):
        out.append(f"section 5.3 lists {[code(r[0]) for r in rows]}; the bands are {list(place.BANDS)}")
    return out


def build():
    try:
        claims()
        band_claims()
        smallest_is_lowest()
        draft_reaches_four_modes()
        files = {"defaults.json": build_defaults(), "evidences.json": build_evidences(),
                 "counts.json": build_counts(), "bands.json": build_bands()}
        properties(files["defaults.json"], files["counts.json"])
        band_properties(files["bands.json"])
        same_as_pair(files["bands.json"])
        removal(files)
        errors(files)
        return files
    except Failed as err:
        raise SystemExit(f"place: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "place", build, errors=place.BAND_ERRORS, decimal_members=DECIMALS,
                      contract_checks=contract_problems))
