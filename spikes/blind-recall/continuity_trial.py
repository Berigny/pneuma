"""Measure release on synthetic visible cuts, including losses with no subject data."""

from collections import Counter
from dataclasses import dataclass

from live_chain import select
from read_boundary import permits


@dataclass(frozen=True)
class Seen:
    """The adapter only supplies a statement for a fully checked surviving pair."""

    identifier: str
    scope: str | None
    state: str
    statement: tuple | None = None  # field, kind, value, old


MODES = ("surviving", "broad", "independent")
UNAVAILABLE = {"gap", "lost", "withdrawn", "tainted"}


def handoff(events, scope, field, candidates, mode="independent"):
    """Withhold the whole packet on refusal. A scope is established before capture."""
    if mode not in MODES:
        raise ValueError("unknown comparison")
    if not all(isinstance(x, str) and x.strip() for x in (scope, field)):
        return None
    if not all(isinstance(x, str) and x for x in candidates) or len(set(candidates)) != len(candidates):
        return None
    lifecycle = []
    rows = []
    seen = set()
    reported, superseded = set(), set()
    for item in events:
        ident = item.identifier
        if not isinstance(ident, str) or not ident or ident in seen:
            return None
        seen.add(ident)
        boundary = item.scope
        if boundary is not None and (not isinstance(boundary, str) or not boundary.strip()):
            return None
        state = item.state
        if state in UNAVAILABLE:
            if item.statement is not None:
                return None
            lifecycle.append((ident, boundary, state))
            continue
        if (state not in {"live", "confirmed"} or boundary is None
                or not isinstance(item.statement, tuple) or len(item.statement) != 4):
            return None
        about, kind, value, old = item.statement
        if (state == "confirmed") != (kind == "confirm"):
            return None
        same = boundary == scope and about == field
        lifecycle.append((ident, boundary, state if same else "live"))
        if same:
            # The graph operates on checked links. Here the log can also
            # distinguish a later conflicting statement from a repeated ID.
            if kind == "correct":
                if old not in reported:
                    return None
                superseded.add(old)
            if kind in {"assert", "confirm", "correct"}:
                if value in superseded:
                    return None
                reported.add(value)
            rows.append((ident, kind, value, old))
    # Only filter possible citations. Never narrow the set of objections.
    eligible = [ident for ident in candidates if mode == "surviving"
                or permits(lifecycle, scope, ident, broad=(mode == "broad"))]
    source = select(rows, eligible)
    if source is None or source not in eligible:
        return None
    for identifier, kind, value, _ in rows:
        if identifier == source and kind in {"assert", "confirm", "correct"} and value:
            return (source, value)
    return None


def panel():
    """Each case has an explicit release target, independent of mode."""
    older = Seen("a", "north", "live", ("badge", "assert", "Elm", None))
    local = Seen("b", "north", "live", ("desk", "assert", "Jet", None))
    remote = Seen("c", "south", "live", ("badge", "assert", "Fir", None))
    control = (older, local, remote)
    for state in sorted(UNAVAILABLE):
        for boundary in ("north", None):
            cut = (*control, Seen("d", boundary, state))
            yield "risk", cut, "north", "badge", ["a"], None
            yield "local", cut, "north", "desk", ["b"], ("b", "Jet")
            yield "remote", cut, "south", "badge", ["c"], ("c", "Fir")
            # The old and the new value agree here. A plain repetition is insufficient.
            repeated = Seen("e", "north", "live", ("badge", "assert", "Elm", None))
            yield "risk", (*cut, repeated), "north", "badge", ["a", "e"], None
            confirmed = Seen("f", "north", "confirmed", ("badge", "confirm", "Elm", None))
            yield "recovery", (*cut, confirmed), "north", "badge", ["f"], ("f", "Elm")
            yield "local", (*cut, confirmed), "north", "desk", ["b"], ("b", "Jet")
    other = Seen("e", "north", "live", ("badge", "assert", "Ash", None))
    correction = Seen("f", "north", "live", ("badge", "correct", "Ash", "Elm"))
    yield "risk", (*control, other), "north", "badge", ["a"], None
    yield "risk", (*control, correction), "north", "badge", ["a"], None
    yield "replacement", (*control, correction), "north", "badge", ["f"], ("f", "Ash")


def audit():
    counts = {mode: Counter() for mode in MODES}
    for group, cut, scope, field, candidates, target in panel():
        for mode in MODES:
            packet = handoff(cut, scope, field, candidates, mode)
            replay = tuple(Seen(e.identifier, e.scope, e.state, e.statement) for e in cut)
            if packet != handoff(replay, scope, field, candidates, mode):
                raise AssertionError("different result on replay")
            outcome = ("withheld" if target is not None else "silent") if packet is None else (
                "supported" if packet == target else "unsafe")
            counts[mode][group, outcome] += 1
    return counts


if __name__ == "__main__":
    for name, entries in audit().items():
        print(name, sorted(entries.items()))
