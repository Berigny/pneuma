"""Deterministic attributed answers for one closed synthetic chat cut."""

from collections import Counter
import unicodedata

import phrasing
import read_partition
import readings
import relevance
import walk_trial


def decide(question, turns, candidates, *, exclude=True, alternatives=True, indexed=True, prefer_clean=True):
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
                reports[turn["id"]] = report
                if (report["path"], report["field"]) == topic:
                    exact.append((offset, report))
                if any(label and relevance._has_caution(label)
                       for label in (report["value"], report["old"])):
                    veto = True
                path, field = topic
                other = report["path"]
                distinct = len(other) == len(path) and other != path
                family = relevance._property(field)
                alias = family is not None and family == relevance._property(report["field"])
                if not distinct and report["field"] != field and (
                        alias or report["kind"] in {"deny", "doubt"}):
                    # Do not silently drop a possible challenge because the
                    # other speaker wording proposed a different field.
                    veto = True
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
        if veto:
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
        def folded(label):
            return unicodedata.normalize("NFC", " ".join(label.casefold().split()))

        if any(row["kind"] == "deny" and folded(row["value"]) == folded(value)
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
