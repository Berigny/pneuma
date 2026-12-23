"""Saturation counts at each level of a place, in Python (design section 8).

Standard library only, whole numbers and exact fractions only: no floating
point and no clock. This is reference code for an experiment (E56-T03), not
a shipped rule. Only the synthetic run takes a seed.

    LevelCounts()               the two counts at every place
      .add(place, nothing)      one gained record, counted at its place and
                                at each place above it
      .at(place)                (gained, nothing) at a place, with
                                everything under it
      .here(place)              the same for records placed exactly there
      .children(place)          the places one level below that hold a record
      .shares(place)            each child's share of the place's two counts,
                                and the share of the records placed exactly
                                there, as exact fractions that add up to 1
    mark(gained, nothing)       saturated, clear or as it was
    run(name)                   a synthetic run of the findings
    table(counts, place)        its rows, as the findings print them

A place is a path of one to three slots, a category, a kind in it and a
kind in that, as design section 8 caps depth at three. A gained record adds
nothing when, by the window's end, no captured reply used it, its lowest
level did not rise and it began no branch of the record tree; this module
is told which, and only counts. Every check is explicit, never `assert`, so
`python3 -O` keeps them.
"""

import fractions

DEPTH = 3
MARKS = ("saturated", "clear")
# The fewest gained records a mark is judged on. The design leaves the
# floor to calibration (section 12, item 4); 20 is a stand-in for the runs
# here and nothing more.
FLOOR = 20
# The name `shares` and `table` give the records placed exactly at a place.
HERE = "(here)"


class CountError(ValueError):
    """A place or a count that cannot be."""


def _place(place):
    place = tuple(place)
    if not 1 <= len(place) <= DEPTH:
        raise CountError("a place has one to three slots")
    for slot in place:
        if not isinstance(slot, str) or not slot or slot == HERE:
            raise CountError("a slot is a name")
    return place


class LevelCounts:
    """How many records each place gained and how many of them added
    nothing, kept at every level.

    `records` is the number of records added and `additions` the number of
    places their counts were added to: at most three a record."""

    def __init__(self):
        self._at = {}
        self._here = {}
        self.records = 0
        self.additions = 0

    def add(self, place, nothing):
        """Count one gained record: 1 more gained, and 1 more adding
        nothing when `nothing`, at its place and at each place above it.
        Returns how many places that was."""
        place = _place(place)
        if not isinstance(nothing, bool):
            raise CountError("a record adds nothing or it adds something")
        step = (1, 1 if nothing else 0)
        for cut in range(1, len(place) + 1):
            was = self._at.get(place[:cut], (0, 0))
            self._at[place[:cut]] = (was[0] + step[0], was[1] + step[1])
        was = self._here.get(place, (0, 0))
        self._here[place] = (was[0] + step[0], was[1] + step[1])
        self.records += 1
        self.additions += len(place)
        return len(place)

    def at(self, place):
        """(gained, nothing) at a place, with everything under it."""
        return self._at.get(_place(place), (0, 0))

    def here(self, place):
        """(gained, nothing) for the records placed exactly at a place."""
        return self._here.get(_place(place), (0, 0))

    def places(self):
        """Every place that holds a record, itself or below, in order."""
        return sorted(self._at)

    def children(self, place):
        """The places one level below `place` that hold a record."""
        place = _place(place)
        return sorted(p for p in self._at if len(p) == len(place) + 1 and p[:len(place)] == place)

    def shares(self, place):
        """Each part of a place's two counts as an exact share of them.

        One row for each child, in order, then one named HERE for the
        records placed exactly at the place. A row is (name, gained,
        nothing, share of the place's gained, share of its adding nothing).
        The shares of each count add up to 1, or are all 0 when the place
        has none of that count."""
        place = _place(place)
        gained, nothing = self.at(place)
        rows = [(child[-1],) + self._at[child] for child in self.children(place)]
        rows.append((HERE,) + self.here(place))
        return [(name, g, a, share(g, gained), share(a, nothing)) for name, g, a in rows]

    def adds_back(self, place):
        """Whether the children's counts and the place's own add back to
        the place's counts exactly, in whole numbers and as shares."""
        gained, nothing = self.at(place)
        rows = self.shares(place)
        whole = sum(r[1] for r in rows) == gained and sum(r[2] for r in rows) == nothing
        parts = (sum(r[3] for r in rows) == (1 if gained else 0)
                 and sum(r[4] for r in rows) == (1 if nothing else 0))
        return whole and parts


def share(part, whole):
    """`part` of `whole` as an exact fraction; 0 of nothing is 0."""
    if not 0 <= part <= whole:
        raise CountError("a part is no more than its whole")
    return fractions.Fraction(part, whole) if whole else fractions.Fraction(0)


def mark(gained, nothing, floor=FLOOR, before=None):
    """A place's saturation mark for a window (design section 8): of
    `gained` records, `nothing` added nothing.

    Saturated when 3 * nothing >= 2 * gained, clear when 3 * nothing <=
    gained, and as it was (`before`: "saturated", "clear" or None for
    never marked) in between or under the floor."""
    if not 0 <= nothing <= gained:
        raise CountError("the records that add nothing are among those gained")
    if gained < floor or gained == 0:
        return before
    if 3 * nothing >= 2 * gained:
        return "saturated"
    if 3 * nothing <= gained:
        return "clear"
    return before


# ---------------------------------------------------------------------------
# The synthetic runs

_MASK = (1 << 64) - 1
_MULTIPLIER = 0x2545F4914F6CDD1D


class Draws:
    """xorshift64* over 64-bit whole numbers, as the scenario format's
    pseudo-words use (docs/contracts/synth.md, section 2.1). The seed is
    the first state and is never 0."""

    def __init__(self, seed):
        if not 0 < seed <= _MASK:
            raise CountError("a seed is 1 to 2^64 - 1")
        self.x = seed

    def below(self, n):
        x = self.x
        x ^= x >> 12
        x ^= (x << 25) & _MASK
        x ^= x >> 27
        self.x = x
        return (((x * _MULTIPLIER) & _MASK) >> 32) % n

    def shuffled(self, items):
        out = list(items)
        for i in range(len(out) - 1, 0, -1):
            j = self.below(i + 1)
            out[i], out[j] = out[j], out[i]
        return out


# Each run: its seed, then for each place how many records it gained and
# how they add nothing. ("exact", n) makes exactly n of them add nothing;
# ("drawn", 3, 10) draws each at 3 in 10.
RUNS = {
    # One kind at 9 in 10 and its siblings near 3 in 10. The kind's own
    # 200 records sit in two kinds of its own and at the kind itself.
    "one-kind": (5631, (
        (("c", "k1", "k1a"), 120, ("exact", 117)),
        (("c", "k1", "k1b"), 60, ("exact", 48)),
        (("c", "k1"), 20, ("exact", 15)),
        (("c", "k2"), 200, ("drawn", 3, 10)),
        (("c", "k3"), 200, ("drawn", 3, 10)),
        (("c", "k4"), 200, ("drawn", 3, 10)),
        (("c",), 100, ("drawn", 3, 10)),
    )),
    # The same category with every kind near 3 in 10, and the records that
    # fit no kind at 9 in 10.
    "no-kind": (5632, (
        (("c", "k1", "k1a"), 120, ("drawn", 3, 10)),
        (("c", "k1", "k1b"), 60, ("drawn", 3, 10)),
        (("c", "k1"), 20, ("drawn", 3, 10)),
        (("c", "k2"), 200, ("drawn", 3, 10)),
        (("c", "k3"), 200, ("drawn", 3, 10)),
        (("c", "k4"), 200, ("drawn", 3, 10)),
        (("c",), 200, ("exact", 180)),
    )),
}


def gained_records(name):
    """A run's gained records as (place, adds nothing), in a drawn order."""
    seed, parts = RUNS[name]
    draws = Draws(seed)
    out = []
    for place, count, how in parts:
        for n in range(count):
            if how[0] == "exact":
                out.append((place, n < how[1]))
            else:
                out.append((place, draws.below(how[2]) < how[1]))
    return draws.shuffled(out)


def run(name):
    """The level counts of one of the findings' runs."""
    counts = LevelCounts()
    for place, nothing in gained_records(name):
        counts.add(place, nothing)
    return counts


def table(counts, place, floor=FLOOR, before="clear"):
    """A place's rows as the findings print them: the place, then each
    part of it from `shares`, and under each child its own parts. A row is
    (name, gained, nothing, share of the parent's gained, share of the
    parent's adding nothing, mark); the first row's shares are None."""
    place = _place(place)
    gained, nothing = counts.at(place)
    rows = [("/".join(place), gained, nothing, None, None, mark(gained, nothing, floor, before))]

    def under(parent):
        for name, g, a, of_gained, of_nothing in counts.shares(parent):
            if name == HERE and len(counts.shares(parent)) == 1:
                continue
            label = "/".join(parent + (name,))
            rows.append((label, g, a, of_gained, of_nothing, mark(g, a, floor, before)))
            if name != HERE:
                under(parent + (name,))

    under(place)
    return rows


# ---------------------------------------------------------------------------
# The report the findings quote: python3 -I tools/ref/saturation.py

def _fraction(f):
    return "-" if f is None else "%d/%d" % (f.numerator, f.denominator)


def report(out):
    for name in RUNS:
        counts = run(name)
        out("### " + name)
        out("")
        out("| Place | Gained | Added nothing | In lowest terms | Share of the gained above | "
            "Share of the adding nothing above | Mark, from clear |")
        out("|---|---|---|---|---|---|---|")
        for label, g, a, of_gained, of_nothing, m in table(counts, ("c",)):
            out("| %s | %d | %d | %s | %s | %s | %s |" % (
                label, g, a, _fraction(share(a, g)) if g else "-", _fraction(of_gained), _fraction(of_nothing), m))
        out("")
        out("%d records, %d additions, at most %d a record." % (counts.records, counts.additions, DEPTH))
        out("")


if __name__ == "__main__":
    report(print)
