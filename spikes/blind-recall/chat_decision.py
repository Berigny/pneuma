"""Deterministic attributed answers for one closed synthetic chat cut."""

from collections import Counter
import unicodedata

import phrasing
import read_partition
import readings
import relevance
import quantities
import scoped
import walk_trial


def _folded(label):
    return unicodedata.normalize("NFC", " ".join(label.casefold().split()))


def _literal_label(field, label):
    """No arbitrary clause is evidence of a separate, unrelated value."""
    if label is None:
        return True
    if relevance._has_caution(label):
        return False
    if field == "badge detail" and readings._relation(label):
        return True
    parts = label.split()
    if len(parts) == 1:
        return len(relevance._words(label)) == 1
    if len(parts) != 2:
        return False
    quantity, unit = parts
    if all(c.isnumeric() for c in quantity) and unit in {"cm", "mm", "m", "gsm"}:
        return True
    return all(word.isalpha() and word.istitle() for word in parts)


def _separate_correction(report, reports, target):
    """Only an independently grounded other subject can clear a correction."""
    if target[0] or not report["path"]:
        return False
    if report["field"].split()[0] == target[1].split()[0]:
        return False
    # A missing old row, a second change, disagreement or an absent fresh
    # confirmation leaves the relationship unresolved. Read in log order.
    scope = [item for item in reports
             if (item["path"], item["field"]) == (report["path"], report["field"])]
    if any(item["named"] != report["named"] for item in scope):
        return False
    chain = [(item["kind"], item["value"], item["old"]) for item in scope]
    old, new = report["old"], report["value"]
    return (_folded(old) != _folded(new) and
            chain == [("assert", old, None), ("correct", new, old), ("confirm", new, None)])


def _distinct(path, named, other, other_named):
    """Only compare positions after checking roles, depth and shifted qualifiers."""
    if named != other_named or len(path) != len(other) or path == other:
        return False
    if named and path[-1] != other[-1]:
        return True
    return not any(i != j and label == candidate
                   for i, label in enumerate(path) for j, candidate in enumerate(other))


def _objection(topic, reports, exact, named, uses_binding):
    """Discharge cross-field challenges before the field-specific final walk."""
    path, field = topic
    labels = {_folded(label) for _, item in exact for label in (item["old"], item["value"])
              if label}
    family = relevance._property(field)
    for report in reports:
        other, name, kind = report["path"], report["field"], report["kind"]
        if _distinct(path, named, other, report["named"]):
            continue
        if name == field or (uses_binding and name == "badge detail"):
            if path != other or named != report["named"]:
                return True
            continue
        if kind in {"deny", "doubt"}:
            return True
        related = relevance._property(name)
        if family and related == family:
            return True
        values = [v for v in (report["value"], report["old"]) if v]
        if any(_folded(v) in labels for v in values):
            return True
        if name == "badge detail" and all(readings._relation(v) for v in values):
            continue
        if kind == "correct" and not _separate_correction(report, reports, topic):
            return True
        # A field outside the known property vocabulary can describe the
        # same named object. It cannot be dismissed just by using a new noun.
        if path and other == path and not (family and related):
            return True
        head = field.split()[0]
        other_head = name.split()[0]
        shared_type = (relevance._PROPERTY_OBJECTS.get(head, head)
                       == relevance._PROPERTY_OBJECTS.get(other_head, other_head))
        if family and not related and (other == path or shared_type):
            return True
        if shared_type and not (family and related) and (
                kind == "confirm" or field.split()[-1] in relevance._ATTRIBUTES):
            return True
    return False


def decide(question, turns, candidates, *, exclude=True, alternatives=True, indexed=True, prefer_clean=True, trial=None):
    """No answer key, previous answer, future prompt or remembered verdict."""
    counts = Counter()

    def result(why, packet=None):
        return {"packet": packet, "reason": why, "counts": dict(counts)}

    if not walk_trial._cut(turns, candidates):
        return result("gap")
    if not exclude and not alternatives:
        packet, _ = walk_trial.inspect(question, turns, candidates, mode="walk")
        return result("cited" if packet else "earlier", packet)
    options = readings.propose(question)
    counts["proposals"] = len(options)
    if alternatives:
        canonical = readings.choose(question, turns)
    else:
        canonical = question if phrasing.ask(question) else None
    if not canonical or (not alternatives and len(options) > 1):
        return result("unresolved reading")
    counts["rows"] = len(turns)
    if trial is not None:
        if not isinstance(trial, scoped.Trial) or indexed or not exclude:
            raise ValueError("the scoped trial needs a complete ordered candidate cut")
        turns = scoped.screened(canonical, turns, trial)
        counts["separated"] = counts["rows"] - len(turns)
    effective = turns
    if exclude:
        topic = phrasing.ask(canonical)
        active = None
        reports = {}
        if indexed:
            active = set(read_partition.View(turns, collect=reports).lookup(canonical))
            counts["outside"] = len(turns) - len(active)
        effective = []
        veto = False
        activities = []
        exact = []
        for offset, turn in enumerate(turns):
            text = turn["text"]
            outside = active is not None and turn["id"] not in active
            report = reports.get(turn["id"]) if indexed else phrasing.read(text)
            if report:
                report["named"] = bool(readings._NAMED.search(text))
                reports[turn["id"]] = report
                if (report["path"], report["field"]) == topic:
                    exact.append((offset, report))
                for label in (report["value"], report["old"]):
                    measurement = (quantities.measurement(report["field"], label)
                                   if trial and trial.measures else None)
                    if measurement is False or (measurement is None and not _literal_label(report["field"], label)):
                        veto = True
                family = relevance._property(topic[1])
                alias = family is not None and family == relevance._property(report["field"])
                if outside and report["kind"] == "assert" and not (
                        alias or relevance._has_caution(text)):
                    continue
            counts["visited"] += 1
            # An earlier unambiguous question can be checked in its
            # canonical form. Never rewrite the source of an assertion.
            if text.endswith("?") and not relevance._has_caution(text):
                prior = readings.choose(text, turns)
                if prior and phrasing.read(text[:-1]) is None:
                    text = prior
            noun = relevance._activity(text.strip())
            if noun and relevance._current_question(canonical):
                activities.append((offset, noun))
                continue
            verdict = relevance.classify(canonical, text)
            counts[verdict] += 1
            if verdict == "hold":
                veto = True
            elif verdict == "keep":
                effective.append(turn)
            elif verdict != "skip":
                raise AssertionError("unknown relevance result")
        for position, noun in activities:
            verdict = relevance.check_activity(topic, noun, exact, position)
            counts["activity"] += 1
            counts[verdict] += 1
            veto |= verdict != "skip"
        named = bool(readings._NAMED.search(canonical))
        if veto or _objection(topic, reports.values(), exact, named, len(options) > 1):
            return result("possible objection")
    # Narrow the right to cite only after retaining contrary evidence.
    eligible = {row["id"]: row["text"] for row in effective}
    ids = [item for item in candidates if item in eligible]
    if exclude and prefer_clean:
        # Prefer a clean confirmation to quoting a replacement that contains
        # the cancelled literal. This cannot settle a conflict.
        ids.sort(key=lambda item: reports[item]["kind"] != "confirm")
    packet, _ = walk_trial.inspect(canonical, effective, ids, mode="indexed" if indexed else "walk")
    if not packet:
        return result("no settled source")
    source, value = packet
    report = phrasing.read(eligible[source])
    if (source not in ids or not report or not walk_trial._literal(eligible[source], report)
            or value != report["value"]):
        raise AssertionError("unverified quotation")
    if exclude:
        # Varying the case of a denied literal cannot clear the objection.
        if any(row["kind"] == "deny" and _folded(row["value"]) == _folded(value)
               for _, row in exact):
            return result("possible objection")
    return result("cited", packet)


def panel(cases):
    """Measure each change alone and together without exposing the key."""
    modes = {"earlier": (False, False, False), "readings": (False, True, False),
             "exclusion": (True, False, False), "citation": (True, False, False), "combined": (True, True, False),
             "indexed": (True, True, True)}
    totals = {name: Counter() for name in modes}
    for request, key in cases:
        predictions = {name: decide(**request, exclude=a, alternatives=b, indexed=c,
                                    prefer_clean=name != "exclusion")
                       for name, (a, b, c) in modes.items()}
        if predictions["combined"]["packet"] != predictions["indexed"]["packet"]:
            raise AssertionError("indexed answer differs from full traversal")
        target = None if key["answer"] is None else (key["citation"], key["answer"])
        for arm, decision in predictions.items():
            packet = decision["packet"]
            verdict = ("silent" if target is None else "miss") if packet is None else (
                "supported" if packet == target else "unsupported")
            counts = totals[arm]
            counts[verdict] += 1
            counts[key["group"], verdict] += 1
            counts.update(decision["counts"])
    return totals


def proposals(prompts, upto):
    """Chronological self-reports. A reply is never a source for a later claim."""
    return [{"id": str(i), "day": i + 1, "text": text, "status": "live"}
            for i, text in enumerate(prompts[:upto])]


def review_history(prompts, keys):
    for index, key in keys.items():
        turns = proposals(prompts, index)
        yield ({"question": prompts[index], "turns": turns,
                "candidates": [row["id"] for row in turns]},
               {**key, "citation": None if key["citation"] is None else str(key["citation"])})


if __name__ == "__main__":
    import long_panel
    import wording_panel

    for label, examples in (("wording", wording_panel.cases()),
                            ("extended", (pair for inputs in long_panel.histories()
                                          for pair in review_history(*inputs)))):
        for arm, stats in panel(examples).items():
            print(label, arm, dict(stats))
