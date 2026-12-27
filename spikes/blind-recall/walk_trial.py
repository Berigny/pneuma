"""Local comparison of checked short answers at one immutable synthetic read."""

from collections import Counter
from functools import partial
import re

import lens_rules
import phrasing
import support
import visit_index
from live_chain import select


MODES = ("prior", "flat", "walk", "indexed")
SCOPE = "fixture-owner"


def _cut(turns, candidates):
    """The fixture guarantees a single speaker. Nothing authenticates external text."""
    seen = set()
    day = 0
    for row in turns:
        identifier = row["id"]
        if (not isinstance(identifier, str) or not identifier.strip() or identifier in seen
                or row["status"] != "live" or type(row["day"]) is not int
                or row["day"] < max(1, day) or not isinstance(row["text"], str)):
            return False
        seen.add(identifier)
        day = row["day"]
    return len(set(candidates)) == len(candidates) and seen.issuperset(candidates)


def _literal(text, proposal):
    value = proposal["value"]
    if not value or proposal["span"] is None:
        return False
    start, end = proposal["span"]
    return 0 <= start < end <= len(text) and text[start:end] == value


def _omits(shorter, longer):
    """True for a proper ordered subsequence, including skipped middle parts."""
    remaining = iter(longer)
    return len(shorter) < len(longer) and all(label in remaining for label in shorter)


def _bindings(question, turns):
    """Use explicit links only. A new report of a replaced value can raise doubt."""
    topic = phrasing.ask(question)
    if topic is None:
        return None
    path, field = topic
    if len(path) > 7:
        return None
    facts = {}
    exact = []
    prior = set()
    replaced = set()
    for turn in turns:
        source = turn["id"]
        text = turn["text"]
        proposal = phrasing.read(text)
        if proposal is None:
            # This experiment has no general way to dismiss unfamiliar objections.
            return None
        if proposal["field"] != field:
            continue
        kind, value, old = (proposal[k] for k in ("kind", "value", "old"))
        if kind in {"assert", "correct", "confirm"} and not _literal(text, proposal):
            return None
        if kind == "correct" and (not old or old not in text):
            return None
        context = proposal["path"]
        if context == path and bool(re.search(r"\bfor\b", question, re.I)) != bool(
                re.search(r"\bfor\b", text, re.I)):
            # A named item and a context can have the same spelling.
            return None
        if _omits(context, path):
            # A caution with a known ancestor can go through X there. Other
            # partial matches have no safe point of attachment. Never silently
            # drop one just because a middle or outer qualifier is absent.
            if context != path[:len(context)] or kind not in {"deny", "doubt"}:
                return None
        if _omits(path, context):
            # The question itself might have omitted the distinguishing part.
            return None
        facts[source] = proposal
        if context != path:
            continue
        if kind == "correct":
            if old not in prior:
                return None
            replaced.add(old)
        if kind in {"assert", "confirm", "correct"}:
            if value in replaced:
                return None
            prior.add(value)
        exact.append((source, kind, value, old))
    return path, facts, exact


def _visits(facts):
    """Ground the visits once per cut. An ancestor caution stays visible to its children."""
    for source, fact in facts.items():
        path = fact["path"]
        # One observation can ground several explicit qualifiers. Each must
        # match at its own depth before a more specific reading can be used.
        for depth in range(len(path) + 1):
            yield source, SCOPE, path[:depth], 0, "O"
            yield source, SCOPE, path[:depth], 2, "O"
        if fact["kind"] in {"deny", "doubt"}:
            yield source, SCOPE, path, 2, "X"
        if fact["kind"] == "correct":
            yield source, SCOPE, path, 4, "O"
            yield source, SCOPE, path, 6, "O"


def _levels(path, source, facts, indexed, disputed):
    visits = tuple(_visits(facts))
    find = visit_index.Directory(visits).lookup if indexed else partial(visit_index.scan, visits)
    binding = facts[source]
    levels = []
    for depth in range(len(path) + 1):
        prefix = path[:depth]
        leaf = depth == len(path)
        # Only sources with this explicit prefix can ground it. Ancestors do
        # not supply missing support. Their contrary evidence still applies.
        origin = find(SCOPE, prefix, 0, "O")
        relations = find(SCOPE, prefix, 2, "O")
        cautions = find(SCOPE, prefix, 2, "X")
        levels.append({
            "key": f"level-{depth}",
            "source": source in origin,
            "identity": binding["path"][:depth] == prefix,
            "relation": source in relations and (not leaf or binding["path"] == path),
            "doubt": (leaf and disputed) or any(facts[item]["path"] != path for item in cautions),
            "replacement": leaf and source in find(SCOPE, path, 4, "O"),
            "observed": leaf and source in find(SCOPE, path, 6, "O"),
        })
    return levels


def inspect(question, turns, candidates, mode="walk"):
    """Return a packet and a separate local derivation. Only the packet is releasable."""
    if mode not in MODES:
        raise ValueError("unknown reader")
    if mode == "prior":
        result = support.decide(question, turns, candidates)
        if result["answer"] is None:
            return None, []
        return (result["citations"][0], result["answer"]), []
    if not _cut(turns, candidates):
        return None, []
    reading = _bindings(question, turns)
    if reading is None:
        return None, []
    path, facts, exact = reading
    source = select(exact, candidates)
    disputed = source is None
    if disputed:
        # Preserve the checked positive and let X evaluate the objection.
        # A defeated assertion alone cannot establish its opposite.
        source = next((item for item, kind, _, _ in exact
                       if item in candidates and kind in {"assert", "correct", "confirm"}), None)
    if source is None or source not in candidates:
        return None, []
    selected = facts[source]
    packet = (source, selected["value"])
    if mode == "flat":
        if disputed:
            return None, []
        # A strong flat check sees all cautions without needing the directory.
        for fact in facts.values():
            ancestor = fact["path"]
            if (len(ancestor) < len(path) and path[:len(ancestor)] == ancestor
                    and fact["kind"] in {"deny", "doubt"}):
                return None, []
        return packet, []
    levels = _levels(path, source, facts, mode == "indexed", disputed)
    result = lens_rules.evaluate(levels, transition=selected["kind"] == "correct")
    return (packet if result["allowed"] else None), result["traces"]


_INDIRECT = re.compile(
    r"What is my ([A-Za-z]+(?: [A-Za-z]+)*) for my "
    r"([A-Za-z]+(?: in my [A-Za-z]+){0,5}) in ([A-Za-z]+)\?"
)


def resolve(question, turns, candidates, mode):
    """Bind an inner question only through an explicitly reported key.

    Example: the lab in West must be identified before looking for the
    station in that lab. A failed subquestion releases no intermediate data.
    """
    match = _INDIRECT.fullmatch(question)
    if not match:
        return None
    field, references, region = match.groups()
    path = [region]
    citations = []
    for role in reversed(references.split(" in my ")):
        request = f"What is my {role} key in {' in '.join(reversed(path))}?"
        packet, _ = inspect(request, turns, candidates, mode)
        if packet is None:
            return None
        citation, key = packet
        if not re.fullmatch(r"K[0-9]{2}", key) or key in path:
            return None
        # Linked identities are single-use within their owning path. A
        # collision in another role can be outside the candidate list.
        parent, field_name = phrasing.ask(request)
        for turn in turns:
            other = phrasing.read(turn["text"])
            if (other is not None and other["path"] == parent
                    and other["field"].endswith(" key") and other["field"] != field_name
                    and any(label and label.casefold() == key.casefold()
                            for label in (other["value"], other["old"]))):
                return None
        citations.append(citation)
        path.append(key)
    request = f"What is my {field} for {' in '.join(reversed(path))}?"
    packet, _ = inspect(request, turns, candidates, mode)
    if packet is None:
        return None
    citation, value = packet
    return (*citations, citation), value


def compare(cases):
    """Count losses and gains on the same rows. Keep keys outside the readers."""
    totals = {m: Counter() for m in MODES}
    for inputs, expected in cases:
        readings = {m: inspect(**inputs, mode=m) for m in MODES}
        if readings["indexed"] != readings["walk"]:
            raise AssertionError("trace or packet differs under indexed lookup")
        target = None if expected["answer"] is None else (expected["citation"], expected["answer"])
        prior = readings["prior"][0]
        for mode, (packet, traces) in readings.items():
            if packet is None:
                outcome = "silent" if target is None else "miss"
            else:
                outcome = "supported" if packet == target else "unsupported"
            entries = totals[mode]
            entries[outcome] += 1
            entries["with-walk"] += bool(traces)
            entries["nested"] += len(traces) > 1
            entries["vs-flat"] += packet != readings["flat"][0]
            if target is not None:
                entries["gained"] += packet == target and prior != target
                entries["lost"] += packet != target and prior == target
    return totals


def timings(panel, rounds=12):
    """Time all public cases per reader with rotated order, including index build."""
    from statistics import median
    from time import perf_counter_ns

    requests = [request for request, _ in panel]
    samples = {mode: [] for mode in MODES}
    for mode in MODES:
        for request in requests:
            inspect(**request, mode=mode)
    for i in range(rounds):
        start = i % len(MODES)
        for mode in MODES[start:] + MODES[:start]:
            then = perf_counter_ns()
            for request in requests:
                inspect(**request, mode=mode)
            samples[mode].append((perf_counter_ns() - then) / len(requests) / 1000)
    return {mode: round(median(times), 1) for mode, times in samples.items()}


if __name__ == "__main__":
    from wording_panel import cases

    panel = cases()
    for group in ["all", *sorted({key["group"] for _, key in panel})]:
        subset = [pair for pair in panel if group == "all" or pair[1]["group"] == group]
        print(group, len(subset))
        for arm, counts in compare(subset).items():
            print(arm, dict(sorted(counts.items())))
    print("microseconds per question", timings(panel))
