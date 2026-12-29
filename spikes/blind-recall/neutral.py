"""E75 only. Recognise earlier requests by reconstructing them from prior reports."""

from collections import Counter
from pathlib import Path
import re
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import checked_read
import delivery
import early_chat
import phrasing
import relevance
from scoped import Trial
import walk_trial


# No free-text tail, optional clause or wildcard. Each slot must be grounded
# before the request. Unknown questions continue through the original reader.
_SOURCE = re.compile(
    r"My ([a-z]+(?: [a-z]+){0,2}) (length|width|height|colour|capacity|fabric) "
    r"for ([A-Z][a-z]+) in ([A-Z][a-z]+(?: [A-Z][a-z]+)?) is [^?.!]+\."
)


def forms(text):
    match = _SOURCE.fullmatch(text)
    if not match or relevance._has_caution(text):
        return
    item, attr, name, place = match.groups()
    report = phrasing.read(text)
    if not report or report["kind"] != "assert" or report["field"] != f"{item} {attr}":
        return
    if report["path"] != (place.lower(), name.lower()):
        return
    marked = f"the {item} marked {name} in {place}"
    yield f"What {attr} did I write down for {marked}?"
    yield f"What exact {attr} did I give {marked}?"
    yield f"Which {attr} was the {item} I listed under {name} in {place}?"
    if attr == "colour":
        yield f"What shade did I put down for {marked}?"
    if attr == "fabric":
        yield f"What did I say {marked} was made from?"
    if attr == "width":
        yield f"How wide is the {item} I assigned to {name} in the {place}?"
    if attr == "height":
        yield f"How high did I say the {item} marked {name} in the {place} stood?"


def compare(question, rows):
    """Full verified history only. Leave selection and the current question unchanged."""
    ids = [r["id"] for r in rows]
    if not walk_trial._cut(rows, ids) or early_chat.objection(question, rows):
        return None, None
    retained = checked_read.exhaustive(question, rows)
    requests, skip = set(), set()
    for row in rows:
        text = row["text"]
        if text in requests:
            skip.add(row["id"])
        elif not text.endswith("?"):
            requests.update(forms(text))

    def check(items):
        return delivery.confirm(question, items, [r["id"] for r in items], trial=Trial.COMBINED)

    old = check(retained)
    if old or not skip:
        return old, old
    return old, check([r for r in retained if r["id"] not in skip])


def historical():
    import chat_decision
    import scope_run
    summary = {}
    for name, histories in scope_run.panels().items():
        counts, rare = Counter(), Counter()
        for prompts, keys in histories:
            for i, key in keys.items():
                rows = chat_decision.proposals(prompts, i)
                ids = [r["id"] for r in rows]
                verdicts = [scope_run.verdict(a, key, ids, i) for a in compare(prompts[i], rows)]
                change = "->".join(verdicts)
                counts[change] += 1
                if key["group"] == "rare":
                    rare[change] += 1
        summary[name] = dict(all=counts, rare=rare)
    return summary


def wording_effect():
    """Post-run diagnostic only. Change past wording without changing the probe itself."""
    import chat_decision
    import scope_run
    import switch_panel
    standard, _ = switch_panel.panel()
    varied, keys = switch_panel.panel(True)
    changed = [i for i in keys if standard[i] != varied[i]]
    result = {}
    for replace in [[], *([i] for i in changed), changed[-2:]]:
        totals = Counter()
        for pos, key in keys.items():
            prompts = [(standard if i in replace else varied)[i][1] for i in range(pos)]
            rows = chat_decision.proposals(prompts, pos)
            answer = compare(varied[pos][1], rows)[1]
            totals[scope_run.verdict(answer, key, [r["id"] for r in rows], pos)] += 1
        result[str(replace)] = totals
    return result


if __name__ == "__main__":
    import json
    print(json.dumps(dict(historical=historical(), wording=wording_effect()), indent=2))
