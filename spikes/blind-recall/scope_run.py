"""Paired scoped reads on a disposable Rust vault. No key enters a decision."""

from collections import Counter
import json
from pathlib import Path
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import checked_read
import delivery
import early_chat
from scoped import Trial


ARMS = ("baseline", "quantities", "subjects", "combined")


def probe(post, index, receipts, prompts, question, number):
    reads = {}
    for full in ((True, False) if number % 2 == 0 else (False, True)):
        reads[full] = checked_read.read(post, question, index, receipts,
                                        complete=full, trial=Trial.COMBINED)
    if reads[True][:2] != reads[False][:2]:
        raise ValueError("ordered selection or checked assertion differed")
    assertion, ids, rows, early = reads[False]
    whole = reads[True][2]
    originals = {pair[0]: prompts[i] for i, pair in enumerate(receipts)}
    if len(originals) != len(receipts) or any(
            row["text"] != originals[row["id"]] for row in whole + rows):
        raise ValueError("prompt body or receipt mismatch")
    decisions = {"combined": assertion}
    blocked = early_chat.objection(question, whole)
    for arm, trial in (("baseline", None), ("quantities", Trial.QUANTITIES), ("subjects", Trial.SUBJECTS)):
        decisions[arm] = None if blocked else delivery.confirm(question, rows, ids, trial=trial)
    for decision in decisions.values():
        if decision:
            source = decision["evidence"]
            text = originals[source["id"]]
            start, end = source["start"], source["end"]
            if (source["id"] not in ids or not 0 <= start < end <= len(text)
                    or text[start:end] != source["quote"] or source["quote"] != decision["value"]):
                raise ValueError("invalid source quote")
    return decisions, early, reads[True][3]


def session(post, prompts):
    index, receipts, answers = checked_read.Index(), [], {}
    cost = 0
    for pos, text in enumerate(prompts):
        if text.endswith("?"):
            answers[pos] = probe(post, index, receipts, prompts, text, len(answers))
        _, elapsed = checked_read.record(post, index, receipts, text, "Recorded.")
        cost += elapsed
    post("/end-session", {"session_id": "synthetic"})
    return answers, [p for p, _ in receipts], cost


def verdict(answer, key, ids, at):
    if key["answer"] is None:
        if key["citation"] is not None:
            raise ValueError("negative key has a citation")
        return "hold" if answer is None else "unsupported"
    source = key["citation"]
    if type(source) is not int or not 0 <= source < at:
        raise ValueError("invalid source position")
    if not answer:
        return "miss"
    if (answer["value"], answer["evidence"]["id"]) != (key["answer"], ids[source]):
        return "unsupported"
    if any(answer["value"].casefold() == value.casefold() for value in key.get("forbidden", ())):
        raise ValueError("inconsistent challenge key")
    return "supported"


def run(bridge, histories, *, log=None):
    tallies = {arm: Counter() for arm in ARMS}
    groups, changes = {}, Counter()
    early, full = [], []
    turns = 0
    maintenance = 0
    for n, (prompts, keys) in enumerate(histories):
        with early_chat.vault(bridge) as post:
            answers, ids, cost = session(post, prompts)
        if set(answers) != set(keys):
            raise ValueError("missing or extra probes")
        turns += len(ids)
        maintenance += cost
        for pos, (decisions, a, b) in answers.items():
            key = keys[pos]
            outcomes = {arm: verdict(decisions[arm], key, ids, pos) for arm in ARMS}
            for arm, outcome in outcomes.items():
                tallies[arm][outcome] += 1
            groups.setdefault(key["group"], Counter())[outcomes["combined"]] += 1
            changes[outcomes["baseline"] + "->" + outcomes["combined"]] += 1
            early.append(a)
            full.append(b)
            if log is not None:
                log.append(dict(session=n, turn=pos, question=prompts[pos], outcomes=outcomes,
                                group=key["group"], assertion=decisions["combined"],
                                expected=key["answer"], citation=key["citation"]))
    return dict(turns=turns, counts=tallies, changes=changes, groups=groups,
                early=checked_read._summarize(early, maintenance),
                full=checked_read._summarize(full, 0))


def panels():
    import fresh_panel
    import independent_panel
    import scope_panel
    return {"earlier": fresh_panel.histories(), "development": independent_panel.histories(),
            "independent": scope_panel.histories()}


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("Supply a trial bridge and a fresh local output directory.")
    folder = Path(sys.argv[2])
    folder.mkdir(exist_ok=False)
    for name, inputs in panels().items():
        log = []
        result = run(sys.argv[1], inputs, log=log)
        (folder / (name + ".json")).write_text(json.dumps(
            dict(summary=result, probes=log), ensure_ascii=False, indent=2), encoding="utf8")
        print(name, result["counts"], result["changes"], flush=True)
