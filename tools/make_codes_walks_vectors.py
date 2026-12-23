#!/usr/bin/env python3
"""Generate the vectors for docs/spikes/codes-and-walks.md.

The spec is the source; this script is its reference implementation in
Python, using only the standard library. It writes its files under
spikes/vectors/ from the rules, and asserts the numbers the design quotes
before writing anything. It owns the files directly in spikes/vectors/ and
those in spikes/vectors/dictionaries/; every other folder there belongs to
another generator (tools/vectors.toml), and --check leaves it alone.

    python3 tools/make_codes_walks_vectors.py           write the files
    python3 tools/make_codes_walks_vectors.py --check   fail if a fresh run differs

Both modes also check against the evidence store's own coordinate/0
vectors, kept under evidence/test-vectors/coordinate/ (evidence/README.md):
that this script's canonical form gives the store's dictionary ids, and that
blocks 0 to 6 use the 70 primes of `kernel/2`.

Codes are always decimal strings in the files, never JSON numbers.
"""

import hashlib
import json
import operator
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "spikes" / "vectors"
STORE_VECTORS = ROOT / "evidence" / "test-vectors" / "coordinate"

# ---------------------------------------------------------------------------
# Primes and blocks (spec section 1)

BLOCKS = 27
POSITIONS = 10
SLOTS = 26
MAX_CITATIONS = 16
LIMIT = 1 << 1024


def first_primes(n):
    found = []
    c = 2
    while len(found) < n:
        if all(c % p for p in found if p * p <= c):
            found.append(c)
        c += 1
    return found


P = first_primes(BLOCKS * POSITIONS)
NEXT_PRIME = first_primes(BLOCKS * POSITIONS + 1)[-1]

MODES = {1: "Text", 2: "Images", 3: "Sound", 4: "Motion", 5: "Measurements", 6: "Actions"}
PAIRS = {
    7: (2, 3), 8: (2, 6), 9: (3, 5), 10: (5, 6), 11: (1, 3), 12: (1, 6),
    13: (3, 4), 14: (4, 6), 15: (1, 2), 16: (1, 5), 17: (2, 4), 18: (4, 5),
}
TRIOS = {
    19: (1, 2, 3), 20: (1, 2, 6), 21: (1, 3, 5), 22: (1, 5, 6),
    23: (2, 3, 4), 24: (2, 4, 6), 25: (3, 4, 5), 26: (4, 5, 6),
}
POSITION_NAMES = ["constraint", "adaptation", "node 0", "node 1", "node 2", "node 3",
                  "node 4", "node 5", "node 6", "node 7"]
CORE_STEPS = ["Constraint", "Adaptation", "Arrival", "Draws on a record", "Source verified",
              "Write step", "Query posed", "Chosen by the index",
              "Quoted with source", "Returned"]

# Positions: 0 constraint, 1 adaptation, 2 to 9 are nodes 0 to 7.
CONSTRAINT, ADAPTATION = 0, 1
NODE = {k: k + 2 for k in range(8)}
REST = {NODE[0], NODE[2], NODE[4], NODE[6]}
EXIT = {NODE[3], NODE[7]}


def modes_of(block):
    if 1 <= block <= 6:
        return (block,)
    if block in PAIRS:
        return PAIRS[block]
    if block in TRIOS:
        return TRIOS[block]
    return ()


def kind_of(block):
    if block == 0:
        return "core"
    if block <= 6:
        return "mode"
    if block <= 18:
        return "pair"
    return "trio"


def block_name(block):
    if block == 0:
        return "Core"
    return "+".join(MODES[m] for m in modes_of(block))


def opposite(m):
    return (m - 1 + 3) % 6 + 1


def check_layout():
    assert len(P) == 270 and P[0] == 2 and P[-1] == 1733, (len(P), P[-1])
    assert NEXT_PRIME == 1741
    # Section 3's tables.
    assert P[0:10] == [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]
    for b, (t, c) in {1: (31, 37), 2: (73, 79), 3: (127, 131), 4: (179, 181),
                      5: (233, 239), 6: (283, 293), 12: (661, 673)}.items():
        assert (P[10 * b], P[10 * b + 1]) == (t, c), b
    assert P[122] == 677 and P[12] == 41 and P[15] == 53 and P[152] == 883
    # Opposites: 1-4, 2-5, 3-6. Pairs join two non-opposite modes; trios take
    # one mode from each opposite pair.
    assert [opposite(m) for m in range(1, 7)] == [4, 5, 6, 1, 2, 3]
    pairs = {frozenset(v) for v in PAIRS.values()}
    want = {frozenset((a, b)) for a in range(1, 7) for b in range(a + 1, 7) if b != opposite(a)}
    assert pairs == want and len(PAIRS) == 12
    trios = {frozenset(v) for v in TRIOS.values()}
    want = {frozenset((a, b, c)) for a in (1, 4) for b in (2, 5) for c in (3, 6)}
    assert trios == want and len(TRIOS) == 8
    for t in TRIOS.values():
        for a in t:
            for b in t:
                if a < b:
                    assert frozenset((a, b)) in pairs


# ---------------------------------------------------------------------------
# Dictionaries (spec section 1)

LATTICE = "pneuma-lattice/0"


def canonical(value):
    """RFC 8785 for values of strings, integers, arrays and objects whose
    strings need no escaping beyond what json.dumps does for printable ASCII."""
    def walk(v):
        if isinstance(v, str):
            assert re.fullmatch(r'[ !#-\[\]-~]*', v), v  # printable ASCII, no quote or backslash
        elif isinstance(v, bool) or v is None:
            pass
        elif isinstance(v, int):
            assert abs(v) <= 2 ** 53 - 1
        elif isinstance(v, list):
            for x in v:
                walk(x)
        elif isinstance(v, dict):
            for k, x in v.items():
                walk(k)
                walk(x)
        else:
            raise AssertionError(type(v))
    walk(value)
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def dictionary_id(d):
    return "sha256:" + hashlib.sha256(canonical(d)).hexdigest()


def lattice_dictionary():
    return {
        "v": "coordinate-dictionary/0",
        "profile": LATTICE,
        "families": [{"name": f"b{b}", "values": "multiset"}
                     for b in sorted(range(BLOCKS), key=lambda b: f"b{b}")],
        "facets": [{"id": f"b{b}.p{i}", "prime": P[10 * b + i]}
                   for b in range(BLOCKS) for i in range(POSITIONS)],
    }


def kinds_profile(parent):
    return f"pneuma-kinds-{address(parent)}/0"


def kinds_dictionary(parent):
    return {
        "v": "coordinate-dictionary/0",
        "profile": kinds_profile(parent),
        "families": [{"name": f"s{s}", "values": "multiset"}
                     for s in sorted(range(1, SLOTS + 1), key=lambda s: f"s{s}")],
        "facets": [{"id": f"s{s}.p{i}", "prime": P[10 * s + i]}
                   for s in range(1, SLOTS + 1) for i in range(POSITIONS)],
    }


def kinds_parents():
    """Every category that has a kinds dictionary: blocks 1-26 and their slots."""
    out = []
    for b in range(1, BLOCKS):
        out.append((b,))
    for b in range(1, BLOCKS):
        for s in range(1, SLOTS + 1):
            out.append((b, s))
    return out


def dictionary_for(profile):
    if profile == LATTICE:
        return lattice_dictionary()
    m = re.fullmatch(r"pneuma-kinds-(b[0-9]+(?:-s[0-9]+)?)/0", profile)
    assert m, profile
    return kinds_dictionary(parse_address(m[1]))


PROFILE_RE = re.compile(r"[a-z][a-z0-9-]*/(0|[1-9][0-9]*)")
FAMILY_RE = re.compile(r"[a-z][a-z0-9-]*")
FACET_RE = re.compile(r"[a-z][a-z0-9-]*\.[a-z0-9][a-z0-9-]*")


def load_check(d):
    """The checks of coordinate/0's 'Loading a dictionary' that can fail for a
    dictionary built in code (steps 2 to 8)."""
    assert set(d) == {"v", "profile", "families", "facets"}
    assert d["v"] == "coordinate-dictionary/0"
    assert PROFILE_RE.fullmatch(d["profile"])
    names = [f["name"] for f in d["families"]]
    assert all(FAMILY_RE.fullmatch(n) for n in names)
    assert all(f["values"] in ("one", "set", "multiset") for f in d["families"])
    assert names == sorted(set(names))  # distinct, code point order
    assert 1 <= len(d["facets"]) <= 4096
    ids = set()
    last = 0
    for f in d["facets"]:
        assert FACET_RE.fullmatch(f["id"]) and f["id"].split(".")[0] in names
        assert f["id"] not in ids
        ids.add(f["id"])
        p = f["prime"]
        assert 2 <= p < 2 ** 31 and all(p % q for q in range(2, int(p ** 0.5) + 1))
        assert p > last
        last = p


# ---------------------------------------------------------------------------
# coordinate/0 operations, for multiset-only dictionaries (spec section 2)

class CoordError(Exception):
    def __init__(self, obj):
        super().__init__(obj)
        self.obj = obj


COORD_RE = re.compile(r"[1-9][0-9]*")


class Dict:
    def __init__(self, d):
        load_check(d)
        self.d = d
        self.profile = d["profile"]
        self.id = dictionary_id(d)
        self.prime = {f["id"]: f["prime"] for f in d["facets"]}
        self.facets = [(f["prime"], f["id"]) for f in d["facets"]]
        self.values = {f["name"]: f["values"] for f in d["families"]}
        assert set(self.values.values()) == {"multiset"}

    def encode(self, facets):
        for f in facets:
            if f not in self.prime:
                raise CoordError({"code": "P_COORDINATE_UNKNOWN_FACET", "facet": f})
        # Every family is a multiset: no cardinality error can arise.
        n = 1
        for f in facets:
            n *= self.prime[f]
            if n >= LIMIT:
                raise CoordError({"code": "P_COORDINATE_RANGE"})
        return str(n)

    def decode(self, coordinate):
        if not isinstance(coordinate, str) or not COORD_RE.fullmatch(coordinate):
            raise CoordError({"code": "P_COORDINATE_SYNTAX"})
        if len(coordinate) > 309 or int(coordinate) >= LIMIT:
            raise CoordError({"code": "P_COORDINATE_RANGE"})
        r = int(coordinate)
        out = []
        for p, fid in self.facets:
            if r == 1:
                break
            e = 0
            while r % p == 0:
                r //= p
                e += 1
            if e:
                out.append({"id": fid, "exponent": e})
        if r != 1:
            raise CoordError({"code": "P_COORDINATE_UNKNOWN_FACTOR"})
        return out

    def divides(self, query, coordinate):
        q = self.decode(query)
        c = {x["id"]: x["exponent"] for x in self.decode(coordinate)}
        return all(c.get(x["id"], 0) >= x["exponent"] for x in q)

    def result(self, fn, *args):
        try:
            return {"expect": fn(*args)}
        except CoordError as e:
            return {"error": e.obj}


DICTS = {}


def dict_of(profile):
    if profile not in DICTS:
        DICTS[profile] = Dict(dictionary_for(profile))
    return DICTS[profile]


# ---------------------------------------------------------------------------
# Categories, steps and routes (spec section 3)

ADDRESS_RE = re.compile(r"b(0|[1-9][0-9]*)((?:-s[1-9][0-9]*)*)")
STEP_RE = re.compile(r"(b(?:0|[1-9][0-9]*)(?:-s[1-9][0-9]*)*)\.p([0-9])")


def address(path):
    return f"b{path[0]}" + "".join(f"-s{s}" for s in path[1:])


def parse_address(text):
    """A category address to its path, or None if it names no category."""
    if not isinstance(text, str):
        return None
    m = ADDRESS_RE.fullmatch(text)
    if not m:
        return None
    path = (int(m[1]),) + tuple(int(x) for x in m[2].split("-s")[1:])
    if path[0] >= BLOCKS or len(path) > 3:
        return None
    if len(path) > 1 and path[0] == 0:
        return None
    if any(not 1 <= s <= SLOTS for s in path[1:]):
        return None
    return path


def parse_step(text):
    if not isinstance(text, str):
        return None
    m = STEP_RE.fullmatch(text)
    if not m:
        return None
    path = parse_address(m[1])
    if path is None:
        return None
    return path, int(m[2])


def step(path, pos):
    return f"{address(path)}.p{pos}"


def step_profile(path):
    return LATTICE if len(path) == 1 else kinds_profile(path[:-1])


def step_facet(path, pos):
    return f"b{path[0]}.p{pos}" if len(path) == 1 else f"s{path[-1]}.p{pos}"


def step_prime(path, pos):
    return P[10 * path[-1] + pos]


LATTICE_BY_PRIME = {P[10 * b + i]: ((b,), i) for b in range(BLOCKS) for i in range(POSITIONS)}


def always_open(path):
    return path == (0,) or (len(path) == 1 and 1 <= path[0] <= 6)


def outward_route(inner, outer):
    """R9: is there a route from inner out to outer?"""
    if len(outer) >= 2:
        return outer[:-1] == inner
    if len(inner) != 1:
        return False
    i, o = inner[0], outer[0]
    if i == 0:
        return 1 <= o <= 26
    if 1 <= i <= 6:
        return o in PAIRS and i in PAIRS[o]
    if i in PAIRS:
        return o in TRIOS and set(PAIRS[i]) <= set(TRIOS[o])
    return False


def lattice_routes():
    out = []
    for i in range(BLOCKS):
        for o in range(BLOCKS):
            if outward_route((i,), (o,)):
                out.append([i, o])
    return out


# ---------------------------------------------------------------------------
# The walk checker (spec section 3)

def refused(at, rule, reason):
    return {"verdict": "refused", "at": at, "rule": rule, "reason": reason}


def check_walk(steps, open_set, constraint, adaptation):
    """Movement rules R1-R11 over a walk of step strings."""
    opened = {parse_address(a) for a in open_set}
    assert None not in opened

    def is_open(path):
        return always_open(path) or path in opened

    if not steps:
        return refused(0, "R10", "empty")
    cur = pos = None
    visited = set()
    pass_from = None
    for at, text in enumerate(steps):
        parsed = parse_step(text)
        if parsed is None:
            return refused(at, "R11", "not-in-dictionary")
        cat, p = parsed
        if at == 0:
            if not is_open(cat):
                return refused(at, "R9", "closed")
            if p != NODE[0]:
                return refused(at, "R10", "not-node-0")
            cur, pos, visited, pass_from = cat, p, {0}, None
            continue
        if (cat, p) == (cur, pos):
            return refused(at, "R11", "self-loop")
        if cat != cur:
            if pos not in EXIT:
                return refused(at, "R7", "hop-not-from-exit")
            if outward_route(cur, cat):
                inward = False
            elif outward_route(cat, cur):
                inward = True
            else:
                return refused(at, "R9", "no-route")
            if not is_open(cat):
                return refused(at, "R9", "closed")
            if p != NODE[0]:
                return refused(at, "R7", "not-node-0")
            if inward and len(visited) < 8:
                return refused(at, "R7", "inward-before-full-round")
            cur, pos, visited, pass_from = cat, p, {0}, None
            continue
        if pos in REST:
            if p != CONSTRAINT:
                return refused(at, "R1", "rest-node-not-to-constraint")
            if not constraint:
                return refused(at, "R2", "constraint-unearned")
            pass_from = pos
        elif pos == CONSTRAINT:
            if p != ADAPTATION:
                return refused(at, "R1", "constraint-not-to-adaptation")
            if not adaptation:
                return refused(at, "R2", "adaptation-unearned")
        elif pos == ADAPTATION:
            allowed = {NODE[1], NODE[3]} if pass_from in (NODE[0], NODE[2]) else {NODE[5], NODE[7]}
            if p not in allowed:
                return refused(at, "R3", "adaptation-not-to-odd-node")
        elif pos in (NODE[1], NODE[5]):
            if p != pos + 1:
                return refused(at, "R4", "step-node-not-to-next")
        elif pos == NODE[3]:
            if p == NODE[4]:
                pass
            elif p == NODE[0]:
                if len(visited) < 8:
                    return refused(at, "R6", "down-before-full-round")
            else:
                return refused(at, "R6", "no-such-move")
        elif pos == NODE[7]:
            if p == NODE[0]:
                if len(visited) < 8:
                    return refused(at, "R6", "down-before-full-round")
            else:
                return refused(at, "R6", "no-such-move")
        else:
            raise AssertionError(pos)
        pos = p
        if p >= 2:
            visited.add(p - 2)
    if pos in REST and not constraint:
        return {"verdict": "lawful-stopped", "missing": "constraint"}
    if pos == CONSTRAINT and not adaptation:
        return {"verdict": "lawful-stopped", "missing": "adaptation"}
    return {"verdict": "lawful"}


def steps_from_primes(primes):
    """A lattice walk written as primes, to steps. None marks a number that is
    not a lattice prime."""
    out = []
    for n in primes:
        hit = LATTICE_BY_PRIME.get(n)
        out.append(None if hit is None else step(*hit))
    return out


def check_prime_walk(primes, open_set, constraint, adaptation):
    steps = steps_from_primes(primes)
    for at, s in enumerate(steps):
        if s is None:
            # Steps before it are checked first: a refusal there comes first.
            head = check_walk(steps[:at], open_set, constraint, adaptation) if at else None
            if head and head["verdict"] == "refused":
                return head
            return refused(at, "R11", "not-in-dictionary")
    return check_walk(steps, open_set, constraint, adaptation)


# ---------------------------------------------------------------------------
# Derived walks and codes (spec section 2)

def derive_walk(place, citations, constraint, adaptation):
    """Section 3's walk for a record placed at `place` (a path)."""
    core = (0,)
    out = [step(core, NODE[0])]
    if not constraint:
        return out
    out.append(step(core, CONSTRAINT))
    if not adaptation:
        return out
    out.append(step(core, ADAPTATION))
    for _ in range(min(citations, MAX_CITATIONS)):
        out += [step(core, NODE[1]), step(core, NODE[2]), step(core, CONSTRAINT), step(core, ADAPTATION)]
    out.append(step(core, NODE[3]))
    for depth in range(1, len(place) + 1):
        cat = place[:depth]
        out += [step(cat, NODE[0]), step(cat, CONSTRAINT), step(cat, ADAPTATION)]
        if depth < len(place):
            out.append(step(cat, NODE[3]))
    return out


def code_profiles(place):
    """The dictionaries a record at `place` carries a code in, in path order."""
    return [LATTICE] + [kinds_profile(place[:d]) for d in range(1, len(place))]


def codes_for(name, place, walk):
    by_profile = {p: [] for p in code_profiles(place)}
    for s in walk:
        path, pos = parse_step(s)
        by_profile[step_profile(path)].append(step_facet(path, pos))
    out = []
    for profile, facets in by_profile.items():
        d = dict_of(profile)
        c = d.encode(facets)
        out.append({
            "name": name,
            "profile": profile,
            "dictionary": d.id,
            "coordinate": c,
            "bits": int(c).bit_length(),
            "facets": d.decode(c),
        })
    return out


def derive_record(place, citations, constraint, adaptation, also=()):
    walks = {"place": derive_walk(place, citations, constraint, adaptation)}
    codes = codes_for("place", place, walks["place"])
    for a in sorted(set(also)):  # a set: a repeated entry counts once
        name = f"also-{address(a)}"
        walks[name] = derive_walk(a, citations, constraint, adaptation)
        codes += codes_for(name, a, walks[name])
    return walks, codes


def lattice_code(place, citations):
    return int(dict_of(LATTICE).encode(
        [step_facet(*parse_step(s)) for s in derive_walk(place, citations, True, True)
         if len(parse_step(s)[0]) == 1]))


# ---------------------------------------------------------------------------
# Shared depth (spec section 4)

def valid_path(t):
    if not (isinstance(t, list) and len(t) == 3 and all(type(x) is int for x in t)):
        return False
    x1, x2, x3 = t
    if not 1 <= x1 <= 26:
        return False
    if not 0 <= x2 <= 26 or not 0 <= x3 <= 26:
        return False
    return not (x2 == 0 and x3 != 0)


def all_paths():
    out = []
    for x1 in range(1, 27):
        out.append((x1, 0, 0))
        for x2 in range(1, 27):
            out.append((x1, x2, 0))
            for x3 in range(1, 27):
                out.append((x1, x2, x3))
    return out


def path_length(t):
    return 1 + (t[1] != 0) + (t[2] != 0)


def z_of(t):
    return t[0] + t[1] * 29 + t[2] * 29 * 29


def times_29_divides(d):
    assert d != 0
    n = 0
    while d % 29 == 0:
        d //= 29
        n += 1
    return n


def shared_depth(a, b):
    """The number of leading slots two paths share; a path's own length with itself."""
    if a == b:
        return path_length(a)
    n = 0
    for i in range(3):
        if a[i] != b[i]:
            break
        n += 1
    return n


def path_number(t):
    """841*x1 + 29*x2 + x3 (spec section 4.1): z with the slots' weights
    turned round, so the first slot weighs most."""
    return 29 * 29 * t[0] + 29 * t[1] + t[2]


def path_range(t):
    """The first and last number of a place and every place under it: its
    own number, to that plus 840 for one slot, 28 for two and 0 for three."""
    first = path_number(t)
    return first, first + (29 * 29 - 1, 29 - 1, 0)[path_length(t) - 1]


def under_by_slots(place, t):
    """Whether path t is the place or under it, slot by slot: t's leading
    slots are the place's present ones."""
    n = path_length(place)
    return t[:n] == place[:n]


def path_number_vectors(paths):
    """Spec section 4.1 and T16: the numbers, their order, and every pair of
    a place with an empty slot and a path, by range against slot by slot."""
    numbers = [path_number(t) for t in paths]
    # Distinct, and in path order: a dictionary order of the slots.
    assert all(a < b for a, b in zip(numbers, numbers[1:]))
    assert sorted(paths) == paths
    assert (numbers[0], numbers[-1]) == (841, 22646) and numbers[-1] < 1 << 16
    assert max(path_range(t)[1] for t in paths) == 22706 < 1 << 16
    places = [t for t in paths if path_length(t) < 3]
    pairs = under = 0
    for place in places:
        first, last = path_range(place)
        n = path_length(place)
        head = place[:n]
        by_range = [t for t, k in zip(paths, numbers) if first <= k <= last]
        by_slots = [t for t in paths if t[:n] == head]
        assert by_range == by_slots, place
        pairs += len(paths)
        under += len(by_slots)
    for t in paths:
        if path_length(t) == 3:
            assert path_range(t) == (path_number(t), path_number(t))
    assert len(places) == 26 + 26 * 26 == 702
    assert pairs == 702 * 18278 == 12831156
    assert under == 26 * 703 + 26 * 26 * 27 == 36530
    cases = []
    for t in [(1, 0, 0), (1, 3, 0), (1, 3, 7), (12, 0, 0), (12, 5, 0), (26, 26, 26),
              (1, 1, 0), (1, 1, 1), (1, 26, 26), (2, 0, 0), (26, 0, 0), (26, 26, 0)]:
        # The range as a list: a number, a first and a last that were all
        # one prime, as (1,26,26)'s 1,621 is, would read as words beside
        # lattice primes (docs/contracts/scan.md, section 11.3).
        cases.append({"path": list(t), "number": path_number(t), "range": list(path_range(t))})
    by_path = {tuple(c["path"]): (c["number"], *c["range"]) for c in cases}
    # The third audit's vectors, as E55-T01 states them.
    assert by_path[(1, 0, 0)] == (841, 841, 1681)
    assert by_path[(1, 3, 0)] == (928, 928, 956)
    assert by_path[(1, 3, 7)][0] == 935
    assert by_path[(12, 0, 0)] == (10092, 10092, 10932)
    assert by_path[(12, 5, 0)] == (10237, 10237, 10265)
    assert by_path[(26, 26, 26)][0] == 22646
    # The last path under a block is short of the end of the block's range.
    assert by_path[(1, 26, 26)][0] == 1621 < 1681 < by_path[(2, 0, 0)][0] == 1682
    digest = hashlib.sha256(b"".join(k.to_bytes(2, "big") for k in numbers)).hexdigest()
    return {
        "about": "a path's number, under which a place and every place under it are one range; spec section 4.1",
        "number": "x1*29^2 + x2*29 + x3",
        "range": "first and last: from the place's own number to that number plus 840 for a path of one slot, 28 for two and 0 for three",
        "first": numbers[0],
        "last": numbers[-1],
        "sha256": digest,
        "layout": "the 18,278 numbers in path order, two bytes each, high byte first; 36,556 bytes",
        "cases": cases,
        "every_pair": {
            "places": len(places),
            "paths": len(paths),
            "pairs": pairs,
            "under": under,
        },
    }


def steps(a, b):
    """The steps between two paths through the place they share (spec
    section 4.2): the slots each has beyond their shared leading slots."""
    return path_length(a) + path_length(b) - 2 * shared_depth(a, b)


def places_above(t):
    """Every place on a path's way up, itself included: its leading slots,
    one more each time."""
    return {t[:n] for n in range(1, path_length(t) + 1)}


def steps_by_places(a, b):
    """The steps counted without the formula: the places on one path's way
    up that are not on the other's."""
    return len(places_above(a) ^ places_above(b))


def steps_vectors(paths, sample):
    """Spec section 4.2 and T17: the vectors, one block's table of steps
    and its pairs counted by shared depth and steps."""
    fixed = [
        ((1, 0, 0), (1, 3, 0), 1), ((1, 0, 0), (1, 3, 7), 2), ((1, 3, 0), (1, 5, 2), 3),
        ((1, 3, 7), (1, 5, 2), 4), ((1, 0, 0), (12, 0, 0), 2),
    ]
    # The third audit's vectors, as E55-T02 states them.
    for a, b, want in fixed:
        assert steps(a, b) == want, (a, b)
    # A place's own kind and its cousins tie on shared depth.
    assert shared_depth((1, 0, 0), (1, 3, 0)) == shared_depth((1, 3, 7), (1, 5, 2)) == 1
    cases = []
    for a, b in [(a, b) for a, b, _ in fixed] + sample:
        assert steps(a, b) == steps(b, a) == steps_by_places(a, b), (a, b)
        cases.append({"a": list(a), "b": list(b), "depth": shared_depth(a, b), "steps": steps(a, b)})
    block = [t for t in paths if t[0] == 1]
    assert len(block) == 703 and block == paths[:703]
    table = bytearray()
    counts = {}
    for i, a in enumerate(block):
        row = bytes(steps(a, b) for b in block)
        for j, b in enumerate(block):
            assert row[j] == steps_by_places(a, b), (a, b)
            assert (row[j] == 0) == (a == b), (a, b)
            if j > i:
                key = (shared_depth(a, b), row[j])
                counts[key] = counts.get(key, 0) + 1
        table += row
    n = len(block)
    assert all(table[i * n + j] == table[j * n + i] for i in range(n) for j in range(i))
    assert sum(counts.values()) == 703 * 702 // 2 == 246753
    by_depth = {}
    for (depth, s), c in sorted(counts.items()):
        by_depth.setdefault(str(depth), {})[str(s)] = c
    # Recomputed on 2026-12-23: of 237,627 pairs at shared depth 1, 26 are
    # 1 step apart and 219,700 are 4.
    assert by_depth == {
        "1": {"1": 26, "2": 26 * 26 + 325, "3": 26 * 25 * 26, "4": 325 * 26 * 26},
        "2": {"1": 26 * 26, "2": 26 * 325},
    }, by_depth
    assert sum(by_depth["1"].values()) == 237627 and by_depth["1"]["4"] == 219700
    # Two blocks share no slot: every two are 2 steps apart.
    assert all(steps((a, 0, 0), (b, 0, 0)) == 2 for a in range(1, 27) for b in range(1, 27) if a != b)
    return {
        "about": "the steps between two paths through the place they share; spec section 4.2",
        "steps": "length(a) + length(b) - 2*depth(a, b)",
        "cases": cases,
        "one_block": {
            "layout": "one byte per ordered pair (a, b) of the 703 paths with x1 = 1: the steps; rows a and columns b both in path order; 703^2 = 494,209 bytes",
            "sha256": hashlib.sha256(bytes(table)).hexdigest(),
            "pairs": "pairs of different paths, each counted once, by shared depth and then by steps",
            "pairs_by_depth_and_steps": by_depth,
        },
    }


def depth_table_digest(paths):
    """SHA-256 over every ordered pair's shared depth, one byte each, rows in
    path order. Built two ways, by leading slots and by powers of 29, which
    must agree byte for byte."""
    n = len(paths)
    zs = [z_of(t) for t in paths]
    zmax = max(zs)
    span = zmax  # differences lie in -(zmax-1) .. zmax-1
    by_diff = bytearray(2 * span + 1)
    for d in range(-span, span + 1):
        by_diff[d + span] = 255 if d == 0 else times_29_divides(d)
    by_diff = bytes(by_diff)
    gather = operator.itemgetter(*zs)
    h = hashlib.sha256()
    counts = {}
    index = {t: i for i, t in enumerate(paths)}
    for t in paths:
        x1, x2, x3 = t
        # By leading slots: zero outside x1's 703 paths.
        inner = bytearray(b"\x01" * 703)
        if x2:
            base = 1 + (x2 - 1) * 27
            inner[base:base + 27] = b"\x02" * 27
            if x3:
                inner[base + x3] = 3
        before = b"\x00" * (703 * (x1 - 1))
        after = b"\x00" * (703 * (26 - x1))
        row = before + bytes(inner) + after
        # By powers of 29: row[b] = times 29 divides z_b - z_a, for b != a.
        za = zs[index[t]]
        window = by_diff[span - za: span - za + zmax + 1]
        other = bytearray(gather(window))
        other[index[t]] = path_length(t)
        assert row == bytes(other), t
        h.update(row)
        for v in set(row):
            counts[v] = counts.get(v, 0) + row.count(v)
    assert sum(counts.values()) == n * n
    return h.hexdigest(), counts


# ---------------------------------------------------------------------------
# Vector builders

def lattice_vectors():
    blocks = []
    for b in range(BLOCKS):
        primes = P[10 * b: 10 * b + 10]
        blocks.append({
            "block": b,
            "kind": kind_of(b),
            "name": block_name(b),
            "modes": list(modes_of(b)),
            "family": f"b{b}",
            "primes": primes,
        })
    dictionaries = [{"profile": LATTICE, "id": dict_of(LATTICE).id,
                     "file": "dictionaries/pneuma-lattice-0.json"}]
    samples = {(12,): "dictionaries/pneuma-kinds-b12-0.json",
               (12, 3): "dictionaries/pneuma-kinds-b12-s3-0.json"}
    for parent in kinds_parents():
        d = Dict(kinds_dictionary(parent))
        dictionaries.append({"profile": d.profile, "id": d.id, "file": samples.get(parent)})
    assert len(dictionaries) == 1 + 26 + 26 * 26
    assert len({x["id"] for x in dictionaries}) == len(dictionaries)
    return {
        "about": "pneuma-lattice/0 and the kinds dictionaries; docs/spikes/codes-and-walks.md section 1",
        "primes": P,
        "positions": [{"position": i, "name": POSITION_NAMES[i], "core_step": CORE_STEPS[i],
                       "core_prime": P[i]} for i in range(POSITIONS)],
        "blocks": blocks,
        "lattice_routes": lattice_routes(),
        "dictionaries": dictionaries,
    }


def coordinate_vectors():
    L = dict_of(LATTICE)
    K12 = dict_of(kinds_profile((12,)))
    K12s3 = dict_of(kinds_profile((12, 3)))
    facets = lambda place, k, t=True, c=True: [
        step_facet(*parse_step(s)) for s in derive_walk(place, k, t, c)
        if len(parse_step(s)[0]) == 1]
    max_code = L.encode(facets((26, 26), 16))
    kind_s3 = K12.encode(["s3.p2", "s3.p0", "s3.p1"])
    enc = [
        ("empty", L, []),
        ("stopped-no-constraint", L, facets((1,), 0, False)),
        ("stopped-no-adaptation", L, facets((1,), 0, True, False)),
        ("uncited-text", L, facets((1,), 0)),
        ("one-citation-text-actions", L, facets((12,), 1)),
        ("list-order", L, list(reversed(facets((12,), 1)))),
        ("max-kind-of-trio-26", L, facets((26, 26), 16)),
        ("kind-b12-s3-at-place", K12, ["s3.p2", "s3.p0", "s3.p1"]),
        ("kind-b12-s3-s5-at-place", K12s3, ["s5.p2", "s5.p0", "s5.p1"]),
        ("unknown-block", L, ["b27.p0"]),
        ("unknown-position", L, ["b1.p10"]),
        ("kinds-facet-in-lattice", L, ["s3.p0"]),
        ("lattice-facet-in-kinds", K12, ["b1.p0"]),
        ("2^1023", L, ["b0.p0"] * 1023),
        ("2^1024", L, ["b0.p0"] * 1024),
    ]
    dec = [
        ("one", L, "1"),
        ("stopped-no-constraint", L, "5"),
        ("stopped-no-adaptation", L, "10"),
        ("uncited-text", L, "18340530"),
        ("one-citation-text-actions", L, "54263996366580"),
        ("max-kind-of-trio-26", L, max_code),
        ("core-repeats", L, "4"),
        ("kind-code-under-its-own-dictionary", K12, kind_s3),
        ("kind-code-under-the-lattice", L, kind_s3),
        ("lattice-code-under-a-kinds-dictionary", K12, "5"),
        ("prime-after-lattice", L, str(NEXT_PRIME)),
        ("syntax-zero", L, "0"),
        ("syntax-leading-zero", L, "018340530"),
        ("syntax-number", L, 18340530),
        ("2^1024", L, str(1 << 1024)),
    ]
    div = [
        ("under-text-uncited-text", L, "37", "18340530"),
        ("under-text-text-actions", L, "37", "54263996366580"),
        ("under-text-actions", L, "673", "54263996366580"),
        ("cites-at-least-1", L, "11", "54263996366580"),
        ("cites-at-least-2", L, "121", "54263996366580"),
        ("cites-at-least-16-max", L, str(11 ** 16), max_code),
        ("cites-at-least-17-max", L, str(11 ** 17), max_code),
        ("query-unknown-factor", L, str(NEXT_PRIME), "18340530"),
        ("coordinate-syntax", L, "37", 18340530),
    ]
    out = {"about": "coordinate/0 cases over pneuma dictionaries, in CER's vector shapes; spec section 2",
           "encode": [], "decode": [], "divides": []}
    for name, d, fs in enc:
        out["encode"].append({"name": name, "dictionary": d.profile, "facets": fs, **d.result(d.encode, fs)})
    for name, d, c in dec:
        out["decode"].append({"name": name, "dictionary": d.profile, "coordinate": c, **d.result(d.decode, c)})
    for name, d, q, c in div:
        out["divides"].append({"name": name, "dictionary": d.profile, "query": q, "coordinate": c,
                               **d.result(d.divides, q, c)})
    # Round trips the generator asserts, as CER's generator does.
    for case in out["encode"]:
        if "expect" in case:
            d = dict_of(case["dictionary"])
            back = d.decode(case["expect"])
            assert sorted(x for f in back for x in [f["id"]] * f["exponent"]) == sorted(case["facets"])
    for case in out["decode"]:
        if "expect" in case:
            d = dict_of(case["dictionary"])
            assert d.encode([f["id"] for f in case["expect"] for _ in range(f["exponent"])]) == case["coordinate"]
    return out


RECORDS = [
    # name, place, citations, constraint, adaptation, also, note
    ("stopped-no-constraint", "b1", 0, False, True, [], "section 3: code 5"),
    ("stopped-no-adaptation", "b1", 0, True, False, [], "section 3: code 10"),
    ("stopped-no-items", "b1", 0, False, False, [], "section 3: code 5"),
    ("stopped-in-a-kind", "b12-s3-s5", 2, True, False, [], "kinds codes are 1 while stopped"),
    ("uncited-text", "b1", 0, True, True, [], "section 3: 18,340,530"),
    ("one-citation-text-actions", "b12", 1, True, True, [], "section 3: 54,263,996,366,580"),
    ("two-citations-text-actions", "b12", 2, True, True, [], "section 3: passes 2^53 - 1"),
    ("text-4-citations", "b1", 4, True, True, [], "below 2^64"),
    ("text-5-citations", "b1", 5, True, True, [], "section 3: passes 2^64"),
    ("text-11-citations", "b1", 11, True, True, [], "below 2^128"),
    ("text-12-citations", "b1", 12, True, True, [], "section 3: passes 2^128"),
    ("trio-26-2-citations", "b26", 2, True, True, [], "below 2^64"),
    ("trio-26-3-citations", "b26", 3, True, True, [], "section 3: passes 2^64"),
    ("trio-26-9-citations", "b26", 9, True, True, [], "below 2^128"),
    ("trio-26-10-citations", "b26", 10, True, True, [], "section 3: passes 2^128"),
    ("max-kind-of-trio-26", "b26-s26", 16, True, True, [], "section 3: 194 bits"),
    ("max-kind-of-trio-26-depth-3", "b26-s26-s26", 16, True, True, [], "same lattice code"),
    ("citations-over-16", "b1", 20, True, True, [], "capped at 16: same code as text-16-citations"),
    ("text-16-citations", "b1", 16, True, True, [], ""),
    ("kind-b12-s3", "b12-s3", 1, True, True, [], "one code per dictionary on the path"),
    ("kind-b12-s3-s5", "b12-s3-s5", 0, True, True, [], ""),
    ("text-also-actions", "b1", 0, True, True, ["b6"], "an also entry gets codes as if it were the place"),
    ("text-also-a-kind", "b1", 1, True, True, ["b6", "b1-s2"], ""),
    ("stopped-also-actions", "b1", 0, True, False, ["b6"], ""),
]


def record_vectors():
    out = []
    for name, place, k, t, c, also, note in RECORDS:
        path = parse_address(place)
        also_paths = [parse_address(a) for a in also]
        walks, codes = derive_record(path, k, t, c, also_paths)
        # Every derived walk is lawful with its categories open.
        for wname, w in walks.items():
            target = path if wname == "place" else parse_address(wname[len("also-"):])
            opened = [address(target[:d]) for d in range(1, len(target) + 1)]
            v = check_walk(w, opened, t, c)
            assert v["verdict"] in ("lawful", "lawful-stopped"), (name, v)
            assert (v["verdict"] == "lawful-stopped") == (not (t and c)), (name, v)
        out.append({
            "name": name,
            "note": note,
            "record": {"place": place, "citations": k, "constraint": t, "adaptation": c, "also": also},
            "expect": {
                "walks": walks,
                "primes": {n: [step_prime(*parse_step(s)) for s in w] for n, w in walks.items()},
                "codes": codes,
            },
        })
    by = {r["name"]: r for r in out}
    lat = lambda n: by[n]["expect"]["codes"][0]["coordinate"]
    assert lat("uncited-text") == "18340530"
    assert lat("one-citation-text-actions") == "54263996366580"
    assert lat("stopped-no-constraint") == "5" and lat("stopped-no-adaptation") == "10"
    assert lat("citations-over-16") == lat("text-16-citations")
    assert int(lat("max-kind-of-trio-26")).bit_length() == 194
    assert lat("max-kind-of-trio-26") == lat("max-kind-of-trio-26-depth-3")
    assert [c["coordinate"] for c in by["stopped-in-a-kind"]["expect"]["codes"]] == ["10", "1", "1"]
    return {"about": "records, their derived walks and codes; spec section 2", "records": out}


def claims_vectors():
    """The design's worked numbers, recomputed (spec section 2)."""
    two53 = 2 ** 53 - 1

    def first_k(place, bound):
        k = 0
        while lattice_code(place, k) <= bound:
            k += 1
        return k

    rows = []

    def claim(text, section, value, holds, detail):
        rows.append({"claim": text, "section": section, "value": value,
                     "verdict": "confirmed" if holds else "wrong", "detail": detail})

    v = 5 * 2 * 3 * 13 * 41 * 31 * 37
    claim("An uncited turn in Text: 5·2·3·13·41·31·37 = 18,340,530", "3", str(v),
          v == 18340530 and v == lattice_code((1,), 0), "equals the derived walk's lattice code")
    v = 5 * 2 * 3 * 7 * 11 * 2 * 3 * 13 * 677 * 661 * 673
    claim("One citation, in Text+Actions: 5·2·3·7·11·2·3·13·677·661·673 = 54,263,996,366,580", "3",
          str(v), v == 54263996366580 and v == lattice_code((12,), 1), "equals the derived walk's lattice code")
    claim("Each verified citation multiplies a code by 462", "3", str(7 * 11 * 2 * 3),
          all(lattice_code((b,), k + 1) == 462 * lattice_code((b,), k) for b in range(1, 27) for k in range(16)),
          "7·11·2·3; checked for every block and 0 to 15 citations")
    k = first_k((12,), two53)
    claim("At its second citation the Text+Actions example passes 2^53 − 1", "3",
          str(lattice_code((12,), 2)), k == 2,
          f"first citation count above 2^53 − 1: {k}; one citation gives {lattice_code((12,), 1).bit_length()} bits")
    k64, k128 = first_k((1,), 2 ** 64 - 1), first_k((1,), 2 ** 128 - 1)
    claim("A Text code passes 2^64 at five citations and 2^128 at twelve", "3",
          f"{lattice_code((1,), 5)} / {lattice_code((1,), 12)}", (k64, k128) == (5, 12),
          f"first counts: {k64} and {k128}")
    k64, k128 = first_k((26,), 2 ** 64 - 1), first_k((26,), 2 ** 128 - 1)
    claim("A trio-26 code passes 2^64 at three citations and 2^128 at ten", "3",
          f"{lattice_code((26,), 3)} / {lattice_code((26,), 10)}", (k64, k128) == (3, 10),
          f"first counts: {k64} and {k128}")
    biggest = max(lattice_code(p, 16) for p in [(b,) for b in range(1, 27)] + [(b, 1) for b in range(1, 27)])
    m = lattice_code((26, 26), 16)
    claim("The largest, 16 citations in a kind of trio 26, has 194 bits", "3", str(m),
          m.bit_length() == 194 and m == biggest,
          f"{m.bit_length()} bits, {len(str(m))} digits; the largest code of any place with 16 citations")
    claim("Primes 2 to 1733 over 27 blocks, 270 facets", "3", f"{P[0]}..{P[-1]}",
          len(P) == 270 and P[-1] == 1733, "the first 270 primes")
    claim("Kinds dictionaries use primes 31 to 1733", "3", f"{P[10]}..{P[269]}",
          (P[10], P[269]) == (31, 1733), "slots 1 to 26")
    claim("18,278 valid paths", "7", str(len(all_paths())),
          len(all_paths()) == 18278 == 26 + 26 ** 2 + 26 ** 3, "26 + 676 + 17,576")
    claim("Stopped codes are 5 or 10", "3", "5 / 10",
          dict_of(LATTICE).encode(["b0.p2"]) == "5"
          and dict_of(LATTICE).encode(["b0.p2", "b0.p0"]) == "10", "")
    assert all(r["verdict"] == "confirmed" for r in rows), rows
    return {"about": "the design's worked numbers, recomputed; spec section 2", "claims": rows}


def W(name, rules, walk, expect, open_=(), constraint=True, adaptation=True, row=None):
    return dict(name=name, rules=rules, walk=walk, expect=expect, open=list(open_),
                constraint=constraint, adaptation=adaptation, row=row)


LAWFUL = {"verdict": "lawful"}


def R(at, rule, reason):
    return refused(at, rule, reason)


TA = [677, 661, 673]  # Text+Actions node 0, constraint, adaptation
TEXT_ROUND = [41, 31, 37, 43, 47, 31, 37, 53, 59, 31, 37, 61, 67, 31, 37, 71]
CORE_ROUND = [5, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29]
TA_ROUND = [677, 661, 673, 683, 691, 661, 673, 701, 709, 661, 673, 719, 727, 661, 673, 733]
# A full round in Text+Images+Actions (b20), a trio that holds Text+Actions.
TIA_ROUND = [1237, 1229, 1231, 1249, 1259, 1229, 1231, 1277, 1279, 1229, 1231, 1283, 1289, 1229, 1231, 1291]

WALKS = [
    # Section 4's table. Text+Actions open, Text+Images closed.
    W("table-5", ["R2"], [5], {"verdict": "lawful-stopped", "missing": "constraint"}, ["b12"], False, True, "5"),
    W("table-5-2", ["R2"], [5, 2], {"verdict": "lawful-stopped", "missing": "adaptation"}, ["b12"], True, False, "5 2"),
    W("table-one-citation", ["R1", "R3", "R4"], [5, 2, 3, 7, 11, 2, 3, 13], LAWFUL, ["b12"], row="5 2 3 7 11 2 3 13"),
    W("table-two-citations", ["R1", "R3", "R4"], [5, 2, 3, 7, 11, 2, 3, 7, 11, 2, 3, 13], LAWFUL, ["b12"],
      row="5 2 3 7 11 2 3 7 11 2 3 13"),
    W("table-outward-hops", ["R7", "R9"], [5, 2, 3, 13, 41, 31, 37, 53] + TA, LAWFUL, ["b12"],
      row="5 2 3 13 → Text 41 31 37 53 → Text+Actions 677 661 673"),
    W("table-3-to-0-early", ["R6"], [5, 2, 3, 13, 41, 31, 37, 53, 41], R(8, "R6", "down-before-full-round"),
      ["b12"], row="5 2 3 13 → Text 41 31 37 53 41"),
    W("table-closed-pair", ["R9"], [5, 2, 3, 13, 41, 31, 37, 53, 883], R(8, "R9", "closed"), ["b12"],
      row="Text 53 → Text+Images 883"),
    # R2: earned halves.
    W("no-items", ["R2"], [5], {"verdict": "lawful-stopped", "missing": "constraint"}, (), False, False),
    W("no-constraint-continues", ["R2"], [5, 2], R(1, "R2", "constraint-unearned"), (), False, True),
    W("no-adaptation-continues", ["R2"], [5, 2, 3], R(2, "R2", "adaptation-unearned"), (), True, False),
    W("no-constraint-in-a-mode", ["R2"], [41, 31], R(1, "R2", "constraint-unearned"), (), False, True),
    W("no-adaptation-in-a-mode", ["R2"], [41, 31, 37], R(2, "R2", "adaptation-unearned"), (), True, False),
    W("no-adaptation-later-pass", ["R2"], [5, 2], {"verdict": "lawful-stopped", "missing": "adaptation"}, (), True, False),
    W("both-items-ends-at-node-0", ["R2"], [5], LAWFUL),
    W("both-items-ends-at-constraint", ["R2"], [5, 2], LAWFUL),
    # R1: a rest node moves only through its own centre, constraint then adaptation.
    W("rest-node-skips-centre", ["R1"], [5, 7], R(1, "R1", "rest-node-not-to-constraint")),
    W("rest-node-to-adaptation", ["R1"], [5, 3], R(1, "R1", "rest-node-not-to-constraint")),
    W("node-2-skips-centre", ["R1"], [5, 2, 3, 7, 11, 13], R(5, "R1", "rest-node-not-to-constraint")),
    W("constraint-to-a-node", ["R1"], [5, 2, 7], R(2, "R1", "constraint-not-to-adaptation")),
    W("hop-from-constraint", ["R1", "R7"], [5, 2, 41], R(2, "R7", "hop-not-from-exit")),
    W("hop-from-adaptation", ["R1", "R7"], [5, 2, 3, 41], R(3, "R7", "hop-not-from-exit")),
    # R3: after adaptation, an odd node of the same path.
    W("adaptation-to-even-node", ["R3"], [5, 2, 3, 11], R(3, "R3", "adaptation-not-to-odd-node")),
    W("adaptation-to-node-0", ["R3"], [5, 2, 3, 5], R(3, "R3", "adaptation-not-to-odd-node")),
    W("adaptation-to-constraint", ["R3"], [5, 2, 3, 2], R(3, "R3", "adaptation-not-to-odd-node")),
    W("write-pass-to-read-node", ["R3"], [5, 2, 3, 19], R(3, "R3", "adaptation-not-to-odd-node")),
    W("read-pass-to-write-node", ["R3"], [5, 2, 3, 13, 17, 2, 3, 7], R(7, "R3", "adaptation-not-to-odd-node")),
    W("read-pass-to-node-5", ["R3"], [5, 2, 3, 13, 17, 2, 3, 19], LAWFUL),
    W("read-pass-to-node-7", ["R3"], [5, 2, 3, 13, 17, 2, 3, 29], LAWFUL),
    W("node-2-back-to-node-1", ["R3"], [5, 2, 3, 7, 11, 2, 3, 7], LAWFUL),
    # R4: 1 goes to 2, 5 goes to 6.
    W("node-1-to-node-3", ["R4"], [5, 2, 3, 7, 13], R(4, "R4", "step-node-not-to-next")),
    W("node-1-to-constraint", ["R4"], [5, 2, 3, 7, 2], R(4, "R4", "step-node-not-to-next")),
    W("node-5-to-node-7", ["R4"], [5, 2, 3, 13, 17, 2, 3, 19, 29], R(8, "R4", "step-node-not-to-next")),
    W("node-5-to-node-6", ["R4"], [5, 2, 3, 13, 17, 2, 3, 19, 23], LAWFUL),
    # R5: 3 to 4 is always allowed.
    W("3-to-4-without-full-round", ["R5"], [5, 2, 3, 13, 17], LAWFUL),
    W("3-to-4-in-a-mode", ["R5"], [5, 2, 3, 13, 41, 31, 37, 53, 59], LAWFUL),
    # R6: the only moves down are 3 to 0 and 7 to 0, each after a full round.
    W("core-3-to-0-early", ["R6"], [5, 2, 3, 13, 5], R(4, "R6", "down-before-full-round")),
    W("7-to-0-early", ["R6"], [5, 2, 3, 13, 17, 2, 3, 29, 5], R(8, "R6", "down-before-full-round")),
    W("full-round-7-to-0-then-3-to-0", ["R6", "R8", "R10"], CORE_ROUND + [5, 2, 3, 13, 5], LAWFUL),
    W("full-round-7-to-0-twice", ["R6", "R8"], CORE_ROUND + [5, 2, 3, 13, 17, 2, 3, 29, 5], LAWFUL),
    W("7-to-4", ["R6"], [5, 2, 3, 13, 17, 2, 3, 29, 17], R(8, "R6", "no-such-move")),
    W("7-to-4-after-full-round", ["R6"], CORE_ROUND + [17], R(16, "R6", "no-such-move")),
    W("7-to-5", ["R6"], [5, 2, 3, 13, 17, 2, 3, 29, 19], R(8, "R6", "no-such-move")),
    W("7-to-constraint", ["R6"], [5, 2, 3, 13, 17, 2, 3, 29, 2], R(8, "R6", "no-such-move")),
    W("3-to-2", ["R6"], [5, 2, 3, 13, 11], R(4, "R6", "no-such-move")),
    W("3-to-1", ["R6"], [5, 2, 3, 13, 7], R(4, "R6", "no-such-move")),
    W("3-to-5", ["R6"], [5, 2, 3, 13, 19], R(4, "R6", "no-such-move")),
    W("3-to-constraint", ["R6"], [5, 2, 3, 13, 2], R(4, "R6", "no-such-move")),
    # R7: hops leave an exit node and land on node 0; inward needs a full round.
    W("hop-from-node-2", ["R7"], [5, 2, 3, 7, 11, 41], R(5, "R7", "hop-not-from-exit")),
    W("hop-lands-on-constraint", ["R7"], [5, 2, 3, 13, 31], R(4, "R7", "not-node-0")),
    W("hop-lands-on-node-3", ["R7"], [5, 2, 3, 13, 53], R(4, "R7", "not-node-0")),
    W("outward-hop-from-node-7", ["R7"], [5, 2, 3, 13, 17, 2, 3, 29, 41], LAWFUL),
    W("inward-before-full-round", ["R7"], [5, 2, 3, 13, 41, 31, 37, 53, 5], R(8, "R7", "inward-before-full-round")),
    W("inward-after-full-round", ["R7", "R8"], [5, 2, 3, 13] + TEXT_ROUND + [5], LAWFUL),
    W("inward-pair-to-mode-early", ["R7"], [5, 2, 3, 13, 677, 661, 673, 701, 41],
      R(8, "R7", "inward-before-full-round"), ["b12"]),
    W("inward-pair-to-mode-after-full-round", ["R7", "R8"], [5, 2, 3, 13] + TA_ROUND + [41], LAWFUL, ["b12"]),
    W("inward-pair-to-other-mode", ["R7", "R8"], [5, 2, 3, 13] + TA_ROUND + [307], LAWFUL, ["b12"]),
    # R8 and R10: entering starts a new round; 3 to 0 and 7 to 0 keep it.
    W("new-round-on-entry", ["R8", "R10"], CORE_ROUND + TEXT_ROUND + [5, 2, 3, 13, 5],
      R(36, "R6", "down-before-full-round")),
    W("start-in-a-mode", ["R10"], [41, 31, 37], LAWFUL),
    W("start-at-constraint", ["R10"], [2], R(0, "R10", "not-node-0")),
    W("start-at-node-3", ["R10"], [13], R(0, "R10", "not-node-0")),
    W("start-in-a-closed-pair", ["R9", "R10"], [883], R(0, "R9", "closed")),
    W("start-in-a-closed-kind", ["R9", "R10"], ["b12-s3.p2"], R(0, "R9", "closed"), ["b12"]),
    W("start-in-an-open-pair", ["R10"], [677, 661, 673], LAWFUL, ["b12"]),
    W("empty", ["R10"], [], R(0, "R10", "empty")),
    # R9: routes, to open categories only.
    W("mode-to-mode", ["R9"], [5, 2, 3, 13, 41, 31, 37, 53, 83], R(8, "R9", "no-route")),
    W("mode-to-opposite-mode", ["R9"], [5, 2, 3, 13, 41, 31, 37, 53, 191], R(8, "R9", "no-route")),
    W("mode-to-pair-without-it", ["R9"], [5, 2, 3, 13, 41, 31, 37, 53, 367], R(8, "R9", "no-route"), ["b7"]),
    W("mode-to-trio", ["R9"], [5, 2, 3, 13, 41, 31, 37, 53, 1237], R(8, "R9", "no-route"), ["b12", "b20"]),
    W("core-to-closed-pair", ["R9"], [5, 2, 3, 13, 883], R(4, "R9", "closed")),
    W("core-to-open-pair", ["R9"], [5, 2, 3, 13] + TA, LAWFUL, ["b12"]),
    W("core-to-open-trio", ["R9"], [5, 2, 3, 13, 1237, 1229, 1231], LAWFUL, ["b20"]),
    W("pair-to-its-trio", ["R9"], [5, 2, 3, 13] + TA + [701, 1237, 1229, 1231], LAWFUL, ["b12", "b20"]),
    W("pair-to-its-closed-trio", ["R9"], [5, 2, 3, 13] + TA + [701, 1237], R(8, "R9", "closed"), ["b12"]),
    W("pair-to-other-trio", ["R9"], [5, 2, 3, 13] + TA + [701, 1171], R(8, "R9", "no-route"), ["b12", "b19"]),
    W("pair-to-pair", ["R9"], [5, 2, 3, 13] + TA + [701, 617], R(8, "R9", "no-route"), ["b12", "b11"]),
    W("trio-to-its-pair", ["R7", "R9"], [5, 2, 3, 13] + TIA_ROUND + [677], LAWFUL, ["b12", "b20"]),
    W("inward-to-closed-pair", ["R9"], [5, 2, 3, 13] + TIA_ROUND + [677], R(20, "R9", "closed"), ["b20"]),
    W("core-to-kind", ["R9"], ["b0.p2", "b0.p0", "b0.p1", "b0.p5", "b12-s3.p2"], R(4, "R9", "no-route"),
      ["b12", "b12-s3"]),
    W("block-to-its-kind", ["R9"], ["b0.p2", "b0.p0", "b0.p1", "b0.p5", "b12.p2", "b12.p0", "b12.p1",
                                    "b12.p5", "b12-s3.p2", "b12-s3.p0", "b12-s3.p1"], LAWFUL, ["b12", "b12-s3"]),
    W("block-to-its-closed-kind", ["R9"], ["b0.p2", "b0.p0", "b0.p1", "b0.p5", "b12.p2", "b12.p0", "b12.p1",
                                           "b12.p5", "b12-s3.p2"], R(8, "R9", "closed"), ["b12"]),
    W("kind-to-its-kind", ["R9"], ["b0.p2", "b0.p0", "b0.p1", "b0.p5", "b12.p2", "b12.p0", "b12.p1", "b12.p5",
                                   "b12-s3.p2", "b12-s3.p0", "b12-s3.p1", "b12-s3.p5",
                                   "b12-s3-s5.p2", "b12-s3-s5.p0", "b12-s3-s5.p1"],
      LAWFUL, ["b12", "b12-s3", "b12-s3-s5"]),
    W("mode-to-its-kind", ["R9"], ["b0.p2", "b0.p0", "b0.p1", "b0.p5", "b1.p2", "b1.p0", "b1.p1", "b1.p5",
                                   "b1-s1.p2"], LAWFUL, ["b1-s1"]),
    W("mode-to-another-blocks-kind", ["R9"], ["b0.p2", "b0.p0", "b0.p1", "b0.p5", "b1.p2", "b1.p0", "b1.p1",
                                              "b1.p5", "b12-s3.p2"], R(8, "R9", "no-route"), ["b12", "b12-s3"]),
    W("kind-to-sibling-kind", ["R9"], ["b12-s3.p2", "b12-s3.p0", "b12-s3.p1", "b12-s3.p5", "b12-s4.p2"],
      R(4, "R9", "no-route"), ["b12", "b12-s3", "b12-s4"]),
    W("kind-to-grandchild", ["R9"], ["b12.p2", "b12.p0", "b12.p1", "b12.p5", "b12-s3-s5.p2"],
      R(4, "R9", "no-route"), ["b12", "b12-s3", "b12-s3-s5"]),
    W("kind-to-pair", ["R9"], ["b1.p2", "b1.p0", "b1.p1", "b1.p5", "b1-s1.p2", "b1-s1.p0", "b1-s1.p1",
                               "b1-s1.p5", "b12.p2"], R(8, "R9", "no-route"), ["b1-s1", "b12"]),
    W("kind-inward-before-full-round", ["R7"], ["b12-s3.p2", "b12-s3.p0", "b12-s3.p1", "b12-s3.p5", "b12.p2"],
      R(4, "R7", "inward-before-full-round"), ["b12", "b12-s3"]),
    # R11: no self-loops; dictionary primes only.
    W("self-loop-node", ["R11"], [5, 5], R(1, "R11", "self-loop")),
    W("self-loop-constraint", ["R11"], [5, 2, 2], R(2, "R11", "self-loop")),
    W("self-loop-in-a-kind", ["R11"], ["b1-s1.p2", "b1-s1.p2"], R(1, "R11", "self-loop"), ["b1-s1"]),
    W("prime-not-in-lattice", ["R11"], [5, 2, 3, 4], R(3, "R11", "not-in-dictionary")),
    W("prime-after-lattice", ["R11"], [1741], R(0, "R11", "not-in-dictionary")),
    W("earlier-refusal-first", ["R11"], [5, 3, 4], R(1, "R1", "rest-node-not-to-constraint")),
    W("same-prime-other-dictionary", ["R11"], ["b3.p2", "b12-s3.p2"], R(1, "R7", "hop-not-from-exit"),
      ["b12", "b12-s3"]),
]

BAD_ADDRESSES = ["b27.p2", "b1.p10", "b0-s1.p2", "b1-s27.p2", "b1-s0.p2", "b1-s1-s1-s1.p2",
                 "b01.p2", "B1.p2", "b1.p2\n", " b1.p2", "b1.P2", "b1-s01.p2", "b1.p٢", "b1"]

# Check order: where one step breaks several rules, the first in this list.
ORDER = [
    W("order-hop-not-from-exit-before-no-route", ["R7", "R9"], [5, 2, 3, 13, 41, 31, 37, 43, 83],
      R(8, "R7", "hop-not-from-exit")),
    W("order-no-route-before-closed", ["R9"], [5, 2, 3, 13, 41, 31, 37, 53, 367], R(8, "R9", "no-route")),
    W("order-closed-before-not-node-0", ["R9", "R7"], [5, 2, 3, 13, 683], R(4, "R9", "closed")),
    W("order-not-node-0-before-full-round", ["R7"], [5, 2, 3, 13, 41, 31, 37, 53, 7], R(8, "R7", "not-node-0")),
    W("order-closed-before-not-node-0-at-start", ["R9", "R10"], [887], R(0, "R9", "closed")),
    W("order-self-loop-before-rest-node", ["R11", "R1"], [5, 5], R(1, "R11", "self-loop")),
    W("order-move-before-earned", ["R1", "R2"], [5, 3], R(1, "R1", "rest-node-not-to-constraint"), (), False, False),
]


def walk_vectors():
    cases = []
    for w in WALKS + ORDER:
        walk = w["walk"]
        if all(isinstance(x, int) for x in walk):
            steps = steps_from_primes(walk)
            if None in steps:
                steps = None
            primes = walk
        else:
            steps = walk
            # A prime names a step only in the lattice (section 0): a walk
            # that reaches a kind is given as steps alone.
            primes = None
            if all(len(parse_step(s)[0]) == 1 for s in steps):
                primes = [step_prime(*parse_step(s)) for s in steps]
        got = None
        if steps is not None:
            got = check_walk(steps, w["open"], w["constraint"], w["adaptation"])
        if primes is not None:
            got_p = check_prime_walk(primes, w["open"], w["constraint"], w["adaptation"])
            assert got is None or got == got_p, (w["name"], got, got_p)
            got = got_p
        assert got == w["expect"], (w["name"], got, w["expect"])
        case = {"name": w["name"], "rules": w["rules"]}
        if w["row"]:
            case["design_row"] = w["row"]
        case.update({"open": w["open"], "constraint": w["constraint"], "adaptation": w["adaptation"]})
        if steps is not None:
            case["steps"] = steps
        if primes is not None:
            case["primes"] = primes
        case["expect"] = got
        cases.append(case)
    for i, s in enumerate(BAD_ADDRESSES):
        got = check_walk([s], [], True, True)
        assert got == R(0, "R11", "not-in-dictionary"), s
        cases.append({"name": f"bad-step-{i + 1:02d}", "rules": ["R11"], "open": [], "constraint": True,
                      "adaptation": True, "steps": [s], "expect": got})
    names = [c["name"] for c in cases]
    assert len(names) == len(set(names))
    # The derived walk of every place and citation count is lawful.
    for path in [tuple(t[:path_length(t)]) for t in all_paths()]:
        opened = [address(path[:d]) for d in range(1, len(path) + 1)]
        for k in (0, 1, 16):
            assert check_walk(derive_walk(path, k, True, True), opened, True, True) == LAWFUL
    # Every prefix of a lawful walk is lawful.
    for c in cases:
        if c["expect"]["verdict"] != "refused" and "steps" in c:
            for n in range(1, len(c["steps"])):
                v = check_walk(c["steps"][:n], c["open"], c["constraint"], c["adaptation"])
                assert v["verdict"] != "refused", (c["name"], n)
    check_3_to_0_after_7_to_0()
    return {
        "about": "movement rules R1-R11 over walks; spec section 3",
        "always_open": ["b0", "b1", "b2", "b3", "b4", "b5", "b6"],
        "reasons": REASONS,
        "cases": cases,
    }


REASONS = [
    {"reason": "empty", "rule": "R10"},
    {"reason": "not-in-dictionary", "rule": "R11"},
    {"reason": "closed", "rule": "R9"},
    {"reason": "not-node-0", "rule": "R10 at the start, R7 on a hop"},
    {"reason": "self-loop", "rule": "R11"},
    {"reason": "hop-not-from-exit", "rule": "R7"},
    {"reason": "no-route", "rule": "R9"},
    {"reason": "inward-before-full-round", "rule": "R7"},
    {"reason": "rest-node-not-to-constraint", "rule": "R1"},
    {"reason": "constraint-unearned", "rule": "R2"},
    {"reason": "constraint-not-to-adaptation", "rule": "R1"},
    {"reason": "adaptation-unearned", "rule": "R2"},
    {"reason": "adaptation-not-to-odd-node", "rule": "R3"},
    {"reason": "step-node-not-to-next", "rule": "R4"},
    {"reason": "down-before-full-round", "rule": "R6"},
    {"reason": "no-such-move", "rule": "R6"},
]


def check_3_to_0_after_7_to_0(max_len=30):
    """R6's consequence: within one stay in the core, a lawful 3 to 0 always
    follows a 7 to 0. Every lawful core walk up to max_len steps."""
    core = (0,)
    frontier = [[step(core, NODE[0])]]
    seen = with_3_to_0 = 0
    while frontier:
        nxt = []
        for w in frontier:
            seen += 1
            if len(w) == max_len:
                continue
            for p in range(POSITIONS):
                cand = w + [step(core, p)]
                if check_walk(cand, [], True, True)["verdict"] != "refused":
                    nxt.append(cand)
                    pos = [parse_step(s)[1] for s in cand]
                    if pos[-2] == NODE[3] and pos[-1] == NODE[0]:
                        with_3_to_0 += 1
                        assert any(pos[j - 1] == NODE[7] and pos[j] == NODE[0] for j in range(1, len(pos) - 1))
        frontier = nxt
    assert seen > 100 and with_3_to_0 > 0, (seen, with_3_to_0)
    return seen, with_3_to_0


def query_vectors(records):
    """Section 3's queries over the records in records.json."""
    by = {r["name"]: r for r in records}

    def place_codes(r):
        return {c["profile"]: c["coordinate"] for c in r["expect"]["codes"] if c["name"] == "place"}

    def lattice_codes(r):
        return [c["coordinate"] for c in r["expect"]["codes"] if c["profile"] == LATTICE]

    def holder(path):
        return step_profile(path), step_facet(path, ADAPTATION), step_facet(path, NODE[0]), step_facet(path, NODE[3])

    out = []

    def under(rec, cat):
        path = parse_address(cat)
        prof, care_f, _, _ = holder(path)
        d = dict_of(prof)
        q = d.encode([care_f])
        c = place_codes(by[rec]).get(prof)
        got = c is not None and d.divides(q, c)
        out.append({"record": rec, "query": "under", "category": cat,
                    "test": {"dictionary": prof, "divides": [q]}, "expect": got})
        return got

    def exactly(rec, cat):
        path = parse_address(cat)
        prof, _, n0, n3 = holder(path)
        d = dict_of(prof)
        q0, q3 = d.encode([n0]), d.encode([n3])
        c = place_codes(by[rec]).get(prof)
        got = c is not None and d.divides(q0, c) and not d.divides(q3, c)
        out.append({"record": rec, "query": "exactly-at", "category": cat,
                    "test": {"dictionary": prof, "divides": [q0], "does_not_divide": [q3]}, "expect": got})
        return got

    def cites(rec, k):
        d = dict_of(LATTICE)
        q = str(11 ** k)
        got = d.divides(q, place_codes(by[rec])[LATTICE])
        out.append({"record": rec, "query": "cites-at-least", "k": k,
                    "test": {"dictionary": LATTICE, "divides": [q]}, "expect": got})
        return got

    def includes(rec, mode):
        d = dict_of(LATTICE)
        qs = [str(P[10 * b + 1]) for b in range(1, BLOCKS) if mode in modes_of(b)]
        assert len(qs) == 9
        got = any(d.divides(q, c) for q in qs for c in lattice_codes(by[rec]))
        out.append({"record": rec, "query": "includes", "mode": MODES[mode],
                    "test": {"dictionary": LATTICE, "any_divides": qs, "codes": "place and also lattice codes"},
                    "expect": got})
        return got

    assert under("uncited-text", "b1") is True
    assert under("one-citation-text-actions", "b1") is False
    assert under("one-citation-text-actions", "b12") is True
    assert under("kind-b12-s3", "b12") is True
    assert under("kind-b12-s3", "b12-s3") is True
    assert under("kind-b12-s3-s5", "b12-s3") is True
    assert under("kind-b12-s3-s5", "b12-s3-s5") is True
    assert under("kind-b12-s3", "b12-s4") is False
    assert under("uncited-text", "b12-s3") is False
    assert under("stopped-no-adaptation", "b1") is False
    assert under("stopped-in-a-kind", "b12") is False
    assert under("text-also-actions", "b6") is False
    assert exactly("one-citation-text-actions", "b12") is True
    assert exactly("kind-b12-s3", "b12") is False
    assert exactly("kind-b12-s3", "b12-s3") is True
    assert exactly("kind-b12-s3-s5", "b12-s3") is False
    assert exactly("kind-b12-s3-s5", "b12-s3-s5") is True
    assert exactly("stopped-no-constraint", "b0") is True
    assert exactly("uncited-text", "b0") is False
    assert cites("one-citation-text-actions", 1) is True
    assert cites("one-citation-text-actions", 2) is False
    assert cites("uncited-text", 1) is False
    assert cites("max-kind-of-trio-26", 16) is True
    assert cites("max-kind-of-trio-26", 17) is False
    assert cites("citations-over-16", 17) is False
    assert includes("one-citation-text-actions", 1) is True
    assert includes("one-citation-text-actions", 6) is True
    assert includes("one-citation-text-actions", 2) is False
    assert includes("uncited-text", 1) is True
    assert includes("uncited-text", 6) is False
    assert includes("text-also-actions", 6) is True
    assert includes("max-kind-of-trio-26", 4) is True
    assert includes("max-kind-of-trio-26", 1) is False
    assert includes("stopped-also-actions", 1) is False
    return {"about": "section 3's queries over records.json; spec section 2", "queries": out}


def shared_depth_vectors():
    paths = all_paths()
    assert len(paths) == 18278 and len(set(paths)) == 18278
    by_len = {}
    for t in paths:
        by_len[path_length(t)] = by_len.get(path_length(t), 0) + 1
    assert by_len == {1: 26, 2: 676, 3: 17576}
    zs = [z_of(t) for t in paths]
    assert len(set(zs)) == len(zs)
    digest, counts = depth_table_digest(paths)
    validity = []
    for t in [[1, 0, 0], [26, 26, 26], [12, 3, 0], [12, 3, 5], [0, 0, 0], [27, 0, 0], [1, 27, 0],
              [1, 0, 1], [1, 1, 27], [-1, 0, 0], [1, -1, 0], [12, 0, 5], [12], [12, 3], [1.0, 0, 0],
              [True, 0, 0]]:
        validity.append({"path": t, "valid": valid_path(t)})
    assert [v["valid"] for v in validity] == [True, True, True, True] + [False] * 12
    fixed = [
        ((12, 0, 0), (12, 0, 0)), ((12, 3, 0), (12, 3, 0)), ((12, 3, 5), (12, 3, 5)),
        ((12, 0, 0), (13, 0, 0)), ((12, 0, 0), (12, 3, 0)), ((12, 3, 0), (12, 4, 0)),
        ((12, 3, 0), (12, 3, 5)), ((12, 3, 5), (12, 3, 6)), ((12, 3, 5), (12, 4, 5)),
        ((12, 3, 5), (13, 3, 5)), ((1, 0, 0), (26, 26, 26)), ((1, 1, 1), (1, 1, 26)),
        ((26, 26, 26), (26, 26, 25)), ((1, 26, 0), (2, 0, 0)), ((1, 0, 0), (1, 26, 26)),
        ((3, 1, 0), (4, 0, 0)),
    ]
    pairs = []
    for a, b in fixed:
        if not (valid_path(list(a)) and valid_path(list(b))):
            continue
        pairs.append({"a": list(a), "b": list(b), "z_a": z_of(a), "z_b": z_of(b), "depth": shared_depth(a, b)})
    # A fixed sample: every 977th path against every 1,013th.
    for a in paths[::977]:
        for b in paths[::1013]:
            pairs.append({"a": list(a), "b": list(b), "z_a": z_of(a), "z_b": z_of(b), "depth": shared_depth(a, b)})
    for p in pairs:
        a, b = tuple(p["a"]), tuple(p["b"])
        if a != b:
            assert times_29_divides(p["z_a"] - p["z_b"]) == p["depth"]
    identical = {str(k): v for k, v in sorted(by_len.items())}
    different = {str(k): counts.get(k, 0) - (by_len.get(k, 0)) for k in (0, 1, 2)}
    different["3"] = counts.get(3, 0) - by_len[3]
    assert different["3"] == 0
    # Counts by construction: 703 paths share each x1, 27 each (x1, x2 != 0).
    n = 18278
    want0 = n * n - 26 * 703 * 703
    want1 = 26 * (703 * 703 - (1 + 26 * 27 * 27))
    want2 = 26 * 26 * (27 * 27 - 27)
    assert (different["0"], different["1"], different["2"]) == (want0, want1, want2), different
    return {
        "about": "shared depth over every pair of the 18,278 valid paths; spec section 4",
        "count": n,
        "by_length": {str(k): v for k, v in sorted(by_len.items())},
        "order": "x1 ascending, then x2, then x3, with 0 (absent) before 1; so (1,0,0), (1,1,0), (1,1,1) ... (1,1,26), (1,2,0) ... (26,26,26)",
        "first": [list(t) for t in paths[:4]],
        "last": list(paths[-1]),
        "z": "x1 + x2*29 + x3*29^2",
        "validity": validity,
        "table": {
            "layout": "one byte per ordered pair (a, b): the shared depth; rows a and columns b both in path order; 18,278^2 = 334,085,284 bytes",
            "sha256": digest,
            "different_pairs_by_depth": different,
            "identical_pairs_by_depth": identical,
        },
        "pairs": pairs,
        "path_number": path_number_vectors(paths),
        "steps": steps_vectors(paths, [(tuple(p["a"]), tuple(p["b"])) for p in pairs]),
    }


def round_trip_vectors(records):
    rec = {r["name"]: r for r in records}["max-kind-of-trio-26"]
    lattice = rec["expect"]["codes"][0]
    assert lattice["profile"] == LATTICE and lattice["bits"] == 194
    code = lattice["coordinate"]
    tagged = {"profile": LATTICE, "dictionary": lattice["dictionary"], "coordinate": code}
    kinds = rec["expect"]["codes"][1]
    tagged_kinds = {"profile": kinds["profile"], "dictionary": kinds["dictionary"], "coordinate": kinds["coordinate"]}
    result = {"hits": [{"id": "synthetic-record-0001", "codes": {"place": [tagged, tagged_kinds]}}]}
    message = {
        "jsonrpc": "2.0",
        "id": 7,
        "result": {
            "content": [{"type": "text", "text": json.dumps(result, separators=(",", ":"))}],
            "structuredContent": result,
        },
    }
    mcp_text = json.dumps(message, separators=(",", ":"))
    export = {"records": [{"id": "synthetic-record-0001", "codes": {"place": [tagged, tagged_kinds]}}]}
    export_text = json.dumps(export, indent=2) + "\n"
    # Python's own round trip.
    m = json.loads(mcp_text)
    assert m["result"]["structuredContent"]["hits"][0]["codes"]["place"][0]["coordinate"] == code
    inner = json.loads(m["result"]["content"][0]["text"])
    assert inner["hits"][0]["codes"]["place"][0]["coordinate"] == code
    assert json.loads(export_text)["records"][0]["codes"]["place"][0]["coordinate"] == code
    n = int(code)
    as_double = float(n)
    assert int(as_double) != n
    checks = []
    for label, q in [("cites at least 16", 11 ** 16), ("cites at least 17", 11 ** 17),
                     ("write step", 13), ("under trio 26 (its adaptation)", P[261]),
                     ("trio 26 node 3: deeper than trio 26", P[265]), ("under Text", 37),
                     ("2^17", 2 ** 17), ("2^18", 2 ** 18)]:
        checks.append({"what": label, "query": str(q), "divides": n % q == 0})
    number_json = '{"profile":"%s","dictionary":"%s","coordinate":%s}' % (LATTICE, lattice["dictionary"], code)
    return {
        "about": "a 194-bit code through JSON, MCP, Node's BigInt and an export file; spec section 5",
        "record": "max-kind-of-trio-26",
        "code": code,
        "bits": n.bit_length(),
        "digits": len(code),
        "tagged": tagged,
        "facets": lattice["facets"],
        "mcp_message": mcp_text,
        "mcp_paths": [
            "result.structuredContent.hits[0].codes.place[0].coordinate",
            "JSON.parse(result.content[0].text).hits[0].codes.place[0].coordinate",
        ],
        "export_file": export_text,
        "export_path": "records[0].codes.place[0].coordinate",
        "bigint_checks": checks,
        "as_double": {
            "shortest": repr(as_double),
            "exact_value_of_that_double": str(int(as_double)),
            "equals_code": False,
        },
        "as_json_number": {
            "text": number_json,
            "evidence0_parse": "E_NUMBER_RANGE",
            "decode_of_the_number": {"code": "P_COORDINATE_SYNTAX"},
        },
    }


# ---------------------------------------------------------------------------
# Writing and checking

def dump(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def build():
    check_layout()
    files = {}
    lat = dict_of(LATTICE)
    files["dictionaries/pneuma-lattice-0.json"] = dump(lat.d)
    files["dictionaries/pneuma-kinds-b12-0.json"] = dump(kinds_dictionary((12,)))
    files["dictionaries/pneuma-kinds-b12-s3-0.json"] = dump(kinds_dictionary((12, 3)))
    files["lattice.json"] = dump(lattice_vectors())
    files["coordinate.json"] = dump(coordinate_vectors())
    recs = record_vectors()
    files["records.json"] = dump(recs)
    files["claims.json"] = dump(claims_vectors())
    files["walks.json"] = dump(walk_vectors())
    files["queries.json"] = dump(query_vectors(recs["records"]))
    files["shared-depth.json"] = dump(shared_depth_vectors())
    files["round-trip.json"] = dump(round_trip_vectors(recs["records"]))
    return files


def store_checks(vec=STORE_VECTORS):
    """The store's coordinate/0 vectors under vec: each valid dictionary's
    id, and kernel/2's primes and families."""
    ids = json.loads((vec / "dictionaries.json").read_text())
    for case in ids["valid"]:
        # A prime written 7.0 or 58.99999999999999999 is the integer its double holds.
        d = json.loads((vec / "dictionaries" / "valid" / f"{case['name']}.json").read_text(),
                       parse_float=lambda t: int(float(t)) if float(t).is_integer() else float(t))
        assert dictionary_id(d) == case["id"], case["name"]
    k2 = json.loads((vec / "dictionaries" / "valid" / "kernel-2.json").read_text())
    assert [f["prime"] for f in k2["facets"]] == P[:70]
    assert all(f["values"] == "multiset" for f in k2["families"])
    assert dictionary_id(k2) != dict_of(LATTICE).id
    sys.stderr.write(f"store checks passed: {len(ids['valid'])} dictionary ids; blocks 0-6 use the primes of `kernel/2`\n")


def owned(out):
    """The files this script answers for under out, whatever their names
    end in: those directly in it and those under dictionaries/, but names
    that start with "." (docs/contracts/README.md, reading 10). --check
    fails on any of them that a fresh run does not write."""
    paths = [p for p in out.iterdir() if p.is_file()]
    paths += [p for p in (out / "dictionaries").rglob("*") if p.is_file()]
    rels = (p.relative_to(out) for p in paths)
    return {r.as_posix() for r in rels if not any(part.startswith(".") for part in r.parts)}


USAGE = "usage: make_codes_walks_vectors.py [--check]\n"


def parse_args(argv):
    check = False
    for a in argv:
        if a == "--check":
            check = True
        else:
            sys.stderr.write(USAGE)
            sys.exit(2)
    return check


def main():
    check = parse_args(sys.argv[1:])
    files = build()
    store_checks()
    if check:
        bad = []
        for rel, text in files.items():
            path = OUT / rel
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                bad.append(rel)
        bad += sorted(owned(OUT) - set(files))
        if bad:
            sys.stderr.write("vectors differ from a fresh run: " + ", ".join(bad) + "\n")
            return 1
        sys.stderr.write(f"{len(files)} vector files match a fresh run\n")
        return 0
    for rel, text in files.items():
        path = OUT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    sys.stderr.write(f"wrote {len(files)} files under {OUT.relative_to(ROOT)}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
