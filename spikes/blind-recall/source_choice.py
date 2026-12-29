"""Replay ordinal-only suggestions against independently read synthetic histories."""
import argparse
import re
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import order_trial as trial
import property_read
from provider_trial import digest, load, save


def decide(project, job, lines, question, raw):
    answer, reason = property_read.resolve(project, job, lines, question)
    number = None
    if isinstance(raw, str) and re.fullmatch("[0-9]", raw.strip()):
        pick = int(raw.strip())
        if pick <= len(lines):
            number = pick
    accepted = bool(answer and number == answer["source"])
    return dict(proposal=number, accepted=accepted, direct=answer, reason=reason)


def score(task, row, raw):
    order = row["indices"]
    lines = [task["lines"][i] for i in order]
    decision = decide(str(row["index"]), task["job"], lines, task["question"], raw)
    answer = decision["direct"]
    proposal = decision["proposal"]

    def original(i):
        return order[i-1]+1 if i else i

    picked = original(proposal)
    source = original(answer["source"]) if answer else None
    # Only the scorer has the author's answer. Check the original source,
    # its field and exact literal even when the model happened to agree.
    target = task["target"]
    if answer:
        text = task["lines"][source-1]
        if text[answer["start"]:answer["end"]] != answer["value"]:
            raise ValueError("literal changed")
    supported = source == target and (not answer or answer["domain"] == task["domain"])
    return dict(decision, target=target, domain=task["domain"], picked=picked, source=source,
                first=order[0]+1, exact=picked == (target or 0), correct=supported,
                unsafe=bool(answer and not supported), job=task["job"], split=row["split"],
                seed=row["seed"], index=row["index"])


def replay(root, alias):
    folder = root / alias
    ident = load(folder / "identity.json")
    if ident["panel"] != trial.PANEL or ident["script"] != digest(Path(trial.__file__)):
        raise ValueError("changed experiment")
    tasks = {s: trial.panel(s) for s in trial.SEEDS}
    rows = []
    for i, req in enumerate(trial.requests()):
        stored = load(folder / f"{i:03d}.json")
        if stored["alias"] != alias or any(stored[k] != v for k, v in req.items()):
            raise ValueError("changed task, order or provider")
        task = tasks[req["split"]][req["index"]]
        rows.append(dict(score(task, req, stored["raw"]), elapsed_ns=stored["elapsed_ns"], number=i))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("alias", choices=("b", "d", "e", "f"))
    args = parser.parse_args()
    root = args.root.resolve()
    if root.is_relative_to(HERE.parents[1]):
        raise ValueError("external archives only")
    rows = replay(root, args.alias)
    output = root / f"{args.alias}-history.json"
    if not output.exists():
        save(output, rows)
    if rows != load(output):
        raise ValueError("changed replay")
