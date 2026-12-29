"""Exploratory follow-up on the evaluation set. Never part of calibration or deployment."""
import argparse
import json
from pathlib import Path
import re
import sys
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import domain_check as check
import domain_generation as gen
import goal_capture
from provider_trial import load, save, provider


def orders(key, lines):
    entries = check.read(key, lines)
    if not entries or None in entries:
        raise ValueError("unparsed comparison input")
    first = entries[0].key.name
    normal = list(range(len(entries)))
    yield "original", normal
    # Preserve the relative order for each subject, including all revisions.
    if any(e.key.name != first for e in entries):
        yield "moved", sorted(normal, key=lambda i: entries[i].key.name == first)


def requests():
    for i, (key, case) in enumerate(gen.samples("evaluation").items()):
        for order, indices in orders(key, case["lines"]):
            frame = gen.frame(case["job"], [case["lines"][j] for j in indices], case["question"])
            for method in ("joint", "line"):
                request = dict(frame)
                if method == "line":
                    request["system"] = (
                        "Pick the single evidence line answering the request. "
                        "Reply with just the line number. Reply 0 if ambiguous, conflicting, unverified, "
                        "withdrawn or missing. A correction requires an observed change from a matching "
                        "earlier value.")
                yield dict(key=key, index=i, frame=request, order=order, indices=indices, method=method)


def run(root, manifest, bridge):
    a, w = map(Path, load(manifest)["d"])
    if load(root / "d/identity.json") != gen.fingerprint(a, w):
        raise ValueError("different provider")
    folder = root / "order"
    folder.mkdir(exist_ok=True)
    fresh = []
    with provider(a, w, **gen.SETTINGS) as generate:
        for i, row in enumerate(requests()):
            if row["order"] == "original" and row["method"] == "joint":
                continue
            path = folder / f"{i}.json"
            if not path.exists():
                start = perf_counter_ns()
                raw = generate(row["frame"])
                save(path, dict(row, raw=raw, elapsed_ns=perf_counter_ns()-start))
            event = load(path)
            if any(event[k] != v for k, v in row.items()):
                raise ValueError("different input")
            fresh.append(dict(frame=row["frame"], raw=json.dumps(dict(proposal=event["raw"]))))
    goal_capture.capture(bridge, "d", fresh)
    save(folder/"receipts.json", fresh)


def replay(root):
    cases = gen.samples("evaluation")
    responses = iter(load(root/"order/receipts.json"))
    result = []
    for i, task in enumerate(requests()):
        original = task["order"] == "original" and task["method"] == "joint"
        row = load(root/"d"/"evaluation"/f"{task['index']:02d}.json" if original else root/"order"/f"{i}.json")
        if row["frame"] != task["frame"]:
            raise ValueError("changed request")
        if not original:
            item = next(responses)
            p, r = item["cold"]
            if (p["text"] != row["frame"]["system"]+"\n"+row["frame"]["user"] or
                    json.loads(r["text"]) != dict(proposal=row["raw"]) or
                    item["receipt"]["reply_id"] != r["id"] or item["receipt"]["prompt_id"] != p["id"]):
                raise ValueError("changed reply")
        key, ix = task["key"], task["indices"]
        case = cases[key]
        entries = check.read(key, case["lines"])
        raw = row["raw"].strip()
        if task["method"] == "joint":
            answer = check.parse(raw, len(ix))
        elif re.fullmatch("[0-9]", raw) and int(raw) <= len(ix):
            answer = (int(raw), entries[ix[int(raw)-1]].key.domain if int(raw) else None)
        else:
            answer = None
        line = ix[answer[0]-1]+1 if answer and answer[0] else 0
        expected = case["target"]
        direct, _ = check.check([entries[j] for j in ix], case["job"], case["question"])
        result.append(dict(key=key, order=task["order"], method=task["method"], raw=raw,
                           original_line=line, positive=bool(expected), multiple=len(set(
                               e.key.name for e in entries)) > 1, invalid=answer is None,
                           subject=bool(expected and line and entries[line-1].key.name == entries[expected-1].key.name),
                           source=bool(expected and line == expected),
                           complete=bool(answer and (line, answer[1]) == (expected or 0, case["domain"])),
                           direct_source=direct["source"] if direct else None))
    if next(responses, None) is not None:
        raise ValueError("extra record")
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--bridge", type=Path)
    parser.add_argument("--manifest", type=Path)
    args = parser.parse_args()
    folder = args.root.resolve()
    if folder.is_relative_to(HERE.parents[1]):
        parser.error("use an external archive")
    if args.bridge:
        run(folder, args.manifest, args.bridge)
    result = replay(folder)
    if args.bridge:
        save(folder/"order.json", result)
    elif load(folder/"order.json") != result:
        raise ValueError("different outcomes")
    for method in ("joint", "line"):
        for order in ("original", "moved"):
            group = [r for r in result if r["method"] == method and r["order"] == order]
            print(method, order, len(group), "complete", sum(r["complete"] for r in group),
                  "multiple-name hits", sum(r["subject"] and r["multiple"] for r in group))
