"""Grades in plain code, in Python (docs/contracts/grades.md).

Standard library only, with no floating point: exact values are fractions
written "n/d". This is the reference that spikes/vectors/grades/ comes from;
the crate pneuma-grade is the second implementation, and where the two
disagree the contract decides. Section numbers below are the contract's.

    level(count), constraint_and_adaptation(constraint, adaptation), levels(counts)   bands (1)
    intact_count(checks, provenance, capture_path)               intact (1)
    product(levels), display(levels), score(levels)              values (2)
    counted_grade(levels), tier(grade)                           grade (3)
    final_grade(counted, standing, without=None)                 final (4)
    recall_state(grade, age, ticks, windows, without=None)       windows (5)
    History(write, spans), ticks(h, now, windows, without=None)  ticks (6)
    needs(counts, target), needs_total(n), needs_kinds(n),
    needs_persons_acts(n), with_needs(counts, n)                 needs (11)

Grades are named in lowercase, as the profile's grade events write them.
Nothing here decides whether a supersession or contradiction stands: the
standing set does (rules/standing.toml), and final_grade applies what it
concludes. Every check is explicit, never `assert`, so `python3 -O` keeps
them.
"""

from fractions import Fraction

# DSS's order, lowest first: Collapsed, Thin, Disputed, Established,
# Durable. A demotion steps one place down it.
GRADES = ("collapsed", "thin", "disputed", "established", "durable")
# The counted grade of each lowest level, 0 to 3. Disputed is never counted.
COUNTED = ("collapsed", "thin", "established", "durable")
# The three graded factors, in the order a level triple lists them.
FACTORS = ("intact", "linked", "constraint_and_adaptation")
# The display value of each level, per factor (design 5).
DISPLAY = ((0, 2, 4, 6), (0, 2, 4, 7), (0, 2, 5, 8))
# The highest count of each level; level 3 has none.
BAND_TOPS = (0, 2, 5)
TIERS = {"collapsed": None, "thin": 1, "disputed": 1, "established": 2, "durable": 3}

# Section 1.1's item kinds, each with the count it adds one to, in the
# table's order.
ITEMS = (("object", "intact"), ("hash", "intact"), ("decrypts", "intact"), ("provenance", "intact"),
         ("capture-path", "intact"), ("schema", "intact"),
         ("previous-turn", "linked"), ("prompt", "linked"), ("turn-id", "linked"), ("citation", "linked"),
         ("later-citation", "linked"), ("link", "linked"),
         ("witness", "constraint"), ("quoted-citation", "constraint"), ("quote-constraint", "constraint"),
         ("setting", "adaptation"), ("next-prompt", "adaptation"), ("copy", "adaptation"),
         ("reuse", "adaptation"), ("quoted-later-citation", "adaptation"))
# The four counts, in the order a counts mapping lists them.
COUNTS = ("intact", "linked", "constraint", "adaptation")
# The parts of what a record still needs (section 11): an item of one of the
# four counts, or of either half of constraint-and-adaptation.
NEEDS = COUNTS + ("either",)
# The kinds only the person's later acts give (section 11.2): the next
# prompt, a copy and a reuse.
PERSONS_ACTS = ("next-prompt", "copy", "reuse")
STATES = ("in", "rolled-off", "expired", "faded", "never")

# The enums of the contract, each in the order of its ALL.
FINAL_STEPS = ("cap", "demote", "mark")
WINDOW_RULES = ("thin-roll-off", "disputed-expiry", "fade-tick", "established-at-start", "fade-out")
ERRORS = ("negative-age", "bad-history", "not-counted", "demoted-and-disputed", "disputed-not-thin")

# The first rule version's windows (pneuma-rules-decay/0's parameters).
WINDOWS = {"thin_rolloff": 1, "disputed_expiry": 2, "fade_every": 7, "fade_out": 3}
WINDOW_NAMES = tuple(WINDOWS)

# A count of one factor's items fits 32 bits; constraint plus adaptation may need 33.
MAX_COUNT = 2 ** 32 - 1
# Ages, periods and ticks the vectors hold stay within JSON's safe integers.
SAFE_INT = 2 ** 53 - 1


class GradeError(ValueError):
    """A refusal with one of ERRORS as its code."""

    def __init__(self, code):
        if code not in ERRORS:
            raise ValueError(f"{code!r} is not a grade error")
        super().__init__(code)
        self.code = code


def _count(value, top=MAX_COUNT):
    if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value <= top:
        raise ValueError(f"{value!r} is not a count from 0 to {top}")
    return value


def _level(value):
    if isinstance(value, bool) or value not in (0, 1, 2, 3):
        raise ValueError(f"{value!r} is not a level")
    return value


def _levels(triple):
    if not isinstance(triple, (list, tuple)) or len(triple) != 3:
        raise ValueError(f"{triple!r} is not three levels")
    return tuple(_level(x) for x in triple)


def _grade(value, names=GRADES):
    if value not in names:
        raise ValueError(f"{value!r} is not one of {names}")
    return value


# ---------------------------------------------------------------------------
# 1. Counts and levels


def level(count):
    """The band of a count: 0 gives 0; 1-2 give 1; 3-5 give 2; 6 or more 3."""
    count = _count(count, 2 * MAX_COUNT)
    for lvl, top in enumerate(BAND_TOPS):
        if count <= top:
            return lvl
    return 3


def constraint_and_adaptation(constraint, adaptation):
    """Constraint plus adaptation when both are at least 1, else 0 (design 5)."""
    constraint, adaptation = _count(constraint), _count(adaptation)
    return constraint + adaptation if constraint >= 1 and adaptation >= 1 else 0


def levels(counts):
    """(intact, linked, constraint-and-adaptation) levels of a counts mapping with the
    members intact, linked, constraint and adaptation."""
    return (level(_count(counts["intact"])), level(_count(counts["linked"])),
            level(constraint_and_adaptation(counts["constraint"], counts["adaptation"])))


def intact_count(checks, provenance, capture_path):
    """The intact count (reading 8): 0 when any of the four checks (a valid
    object, bytes that match their hash, decryption, a valid schema) failed,
    which none can be missing; otherwise those four, plus the provenance and
    the named capture path when each is present."""
    if not isinstance(checks, (list, tuple)) or len(checks) != 4 or not all(isinstance(c, bool) for c in checks):
        raise ValueError("four check results, each passed (True) or failed (False)")
    if not isinstance(provenance, bool) or not isinstance(capture_path, bool):
        raise ValueError("provenance and capture path are present (True) or missing (False)")
    if not all(checks):
        return 0
    return 4 + int(provenance) + int(capture_path)


# ---------------------------------------------------------------------------
# 2. Exact product and display values


def fraction(value):
    """A Fraction written "n/d" in lowest terms, "0/1" for zero."""
    return f"{value.numerator}/{value.denominator}"


def product(triple):
    """The stored product of the exact values L/3: l1*l2*l3/27, as "n/d"."""
    l1, l2, l3 = _levels(triple)
    return fraction(Fraction(l1 * l2 * l3, 27))


def display(triple):
    """The three display values: intact, linked, constraint-and-adaptation."""
    return tuple(DISPLAY[i][lvl] for i, lvl in enumerate(_levels(triple)))


def score(triple):
    """The display values multiplied: shown only, never read by a rule or
    an order."""
    a, b, c = display(triple)
    return a * b * c


# ---------------------------------------------------------------------------
# 3. The counted grade and the recall tier


def counted_grade(triple):
    """The lowest level sets the grade: 0 Collapsed, 1 Thin, 2 Established,
    3 Durable."""
    return COUNTED[min(_levels(triple))]


def tier(grade):
    """Where a grade sorts in recall, highest first; None for Collapsed."""
    return TIERS[_grade(grade)]


def step_down(grade):
    """One place down DSS's order; Collapsed stays."""
    return GRADES[max(0, GRADES.index(_grade(grade)) - 1)]


# ---------------------------------------------------------------------------
# 4. The final grade


def _flag(standing, name):
    value = standing[name]
    if not isinstance(value, bool):
        raise ValueError(f"standing {name} is {value!r}, not a boolean")
    return value


def final_grade(counted, standing, without=None):
    """{counted, capped, grade}: the counted grade, the grade after the
    model-written cap, and the final grade after the standing set's
    conclusions (reading 1).

    standing: {cap, demoted, disputed}. cap: the record is model-written and
    no item has been counted for it since its write. demoted and disputed:
    what the standing set concludes for it. without: one of FINAL_STEPS, the
    removal seam. Raises GradeError for a counted grade of Disputed, and for
    conclusions the standing set never gives: both at once, or Disputed for
    a record whose grade after the cap is not Thin."""
    if without is not None and without not in FINAL_STEPS:
        raise ValueError(f"{without!r} is not a final step")
    _grade(counted)
    cap, demoted, disputed = (_flag(standing, n) for n in ("cap", "demoted", "disputed"))
    if counted not in COUNTED:
        raise GradeError("not-counted")
    if demoted and disputed:
        raise GradeError("demoted-and-disputed")
    capped = counted
    if cap and without != "cap" and GRADES.index(counted) > GRADES.index("thin"):
        capped = "thin"
    if disputed and capped != "thin":
        raise GradeError("disputed-not-thin")
    grade = capped
    if demoted and without != "demote":
        grade = step_down(capped)
    elif disputed and without != "mark":
        grade = "disputed"
    return {"counted": counted, "capped": capped, "grade": grade}


# ---------------------------------------------------------------------------
# 5. Windows and the recall state


def windows(value=None):
    """A windows mapping, checked: four counts of periods or ticks."""
    value = dict(WINDOWS if value is None else value)
    if tuple(value) != WINDOW_NAMES:
        raise ValueError(f"windows are {WINDOW_NAMES}, in that order")
    for name in WINDOW_NAMES:
        _count(value[name])
    return value


def _age(value):
    if isinstance(value, bool) or not isinstance(value, int) or abs(value) > SAFE_INT:
        raise ValueError(f"{value!r} is not an age")
    return value


def recall_state(grade, age, ticks_, w, without=None):
    """in, rolled-off, expired, faded or never, for a final grade at an age
    with its fade ticks. Raises GradeError("negative-age")."""
    if without is not None and without not in WINDOW_RULES:
        raise ValueError(f"{without!r} is not a window rule")
    _grade(grade)
    age = _age(age)
    _count(ticks_, SAFE_INT)
    w = windows(w)
    if age < 0:
        raise GradeError("negative-age")
    if grade == "collapsed":
        return "never"
    if grade == "thin" and without != "thin-roll-off" and age >= w["thin_rolloff"]:
        return "rolled-off"
    if grade == "disputed" and without != "disputed-expiry" and age >= w["disputed_expiry"]:
        return "expired"
    if grade == "established" and without != "fade-out" and ticks_ >= w["fade_out"]:
        return "faded"
    return "in"


# ---------------------------------------------------------------------------
# 6. History and fade ticks


class History:
    """A record's final grade as each period starts (reading 2), as spans:
    (age, grade) pairs, ages strictly ascending from 0, each grade holding
    from the start of period write + age until the next span. The first
    span's grade is the one the record was written at; nothing reads it as
    a period's start, since no tick falls at age 0. The last holds for
    every later period."""

    def __init__(self, write, spans):
        if isinstance(write, bool) or not isinstance(write, int) or abs(write) > SAFE_INT:
            raise ValueError(f"{write!r} is not a period")
        if not isinstance(spans, (list, tuple)) or not spans:
            raise GradeError("bad-history")
        last = -1
        for span in spans:
            if not isinstance(span, (list, tuple)) or len(span) != 2:
                raise ValueError(f"{span!r} is not an (age, grade) pair")
            age, grade = span
            _grade(grade)
            if isinstance(age, bool) or not isinstance(age, int) or age > SAFE_INT:
                raise ValueError(f"{age!r} is not an age")
            if age <= last or (last == -1 and age != 0):
                raise GradeError("bad-history")
            last = age
        self.write = write
        self.spans = tuple((a, g) for a, g in spans)

    def at_start(self, age):
        """The grade as period write + age starts."""
        grade = self.spans[0][1]
        for a, g in self.spans:
            if a > age:
                break
            grade = g
        return grade


def _multiples(lo, hi, step):
    """How many multiples of step lie in lo..hi, both ends included."""
    if hi < lo:
        return 0
    return hi // step - (lo - 1) // step


def ticks(h, now, w, without=None):
    """The fade ticks of a history as of period now: one at each age that is
    a positive multiple of fade_every, up to now's age, at which the record
    was Established as that period started (design 5; reading 2). A pure
    function of the history, whatever ran when, so a period in which no
    pass ran still yields its tick. Raises GradeError("negative-age")."""
    if without is not None and without not in WINDOW_RULES:
        raise ValueError(f"{without!r} is not a window rule")
    w = windows(w)
    if isinstance(now, bool) or not isinstance(now, int) or abs(now) > SAFE_INT:
        raise ValueError(f"{now!r} is not a period")
    age = now - h.write
    if age < 0:
        raise GradeError("negative-age")
    every = w["fade_every"]
    if without == "fade-tick" or every == 0:
        return 0
    total = 0
    bounds = [a for a, _ in h.spans[1:]] + [age + 1]
    for (start, grade), end in zip(h.spans, bounds):
        if without == "established-at-start" or grade == "established":
            total += _multiples(max(start, 1), min(end - 1, age), every)
    return total


# ---------------------------------------------------------------------------
# 11. What a record still needs (a candidate, outside every tool result)


def band_floor(lvl):
    """The lowest count of a level: 0, 1, 3 and 6 (section 1.3)."""
    lvl = _level(lvl)
    return 0 if lvl == 0 else BAND_TOPS[lvl - 1] + 1


def needs(counts, target):
    """{intact, linked, constraint, adaptation, either}: the fewest more
    items a record's counts need before the count gives the grade target or
    a higher one. It explains and changes nothing: the counts are read and
    left as they were, and no grade, rule or order reads the result.

    The lowest level sets the grade, so each factor must reach the target's
    level by itself. intact and linked: the level's lowest count, less the
    count. constraint-and-adaptation is 0 while either half is empty, so
    constraint and adaptation are each 1 for an empty half; either is what
    the sum then still lacks, in items of either half. A target of
    Collapsed needs nothing. Raises GradeError("not-counted") for Disputed,
    which no count gives."""
    _grade(target)
    if target not in COUNTED:
        raise GradeError("not-counted")
    floor = band_floor(COUNTED.index(target))
    have = {name: _count(counts[name]) for name in COUNTS}
    out = {"intact": max(0, floor - have["intact"]), "linked": max(0, floor - have["linked"]),
           "constraint": 0, "adaptation": 0, "either": 0}
    if floor > 0:
        out["constraint"] = int(have["constraint"] == 0)
        out["adaptation"] = int(have["adaptation"] == 0)
        out["either"] = max(0, floor - max(have["constraint"], 1) - max(have["adaptation"], 1))
    return out


def _needs(n):
    if not isinstance(n, dict) or tuple(n) != NEEDS:
        raise ValueError(f"needs are {NEEDS}, in that order")
    return {name: _count(n[name]) for name in NEEDS}


def needs_total(n):
    """The fewest more items in all."""
    return sum(_needs(n).values())


def needs_kinds(n):
    """The item kinds (section 1.1) that can fill each part still short, in
    the table's order: a part's own kinds, and both halves' for either."""
    n = _needs(n)
    out = {}
    for part in NEEDS:
        if n[part]:
            takes = ("constraint", "adaptation") if part == "either" else (part,)
            out[part] = [kind for kind, factor in ITEMS if factor in takes]
    return out


def needs_persons_acts(n):
    """The label: among the kinds that can fill what is short, those only
    the person's later acts give. It names them and asks no one for them."""
    kinds = {kind for part in needs_kinds(n).values() for kind in part}
    return [kind for kind, _ in ITEMS if kind in kinds and kind in PERSONS_ACTS]


def with_needs(counts, n):
    """The counts once the fewest items are added, as a new mapping, the
    items of either half added to constraint: the sum, and so the level, is
    the same whichever half takes them."""
    n = _needs(n)
    out = {name: _count(counts[name]) + n[name] for name in COUNTS}
    out["constraint"] += n["either"]
    return out
