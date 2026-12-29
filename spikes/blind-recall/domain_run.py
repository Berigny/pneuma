"""Trial ledger, decision replay and provider histories on a common task panel."""
import argparse
from collections import Counter
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import domain_check as checker
from domain_generation import JOBS, MODES, PANEL, SETTINGS, SPLITS, prompt, samples
import goal_capture
import goal_select
from provider_trial import digest, load, save


def preserve(root, bridge):
    """Retain identical inputs and raw replies through the cold-read control."""
    for split in SPLITS:
        for provider in MODES:
            folder = root/provider/split
            dest = folder/"receipts.json"
            if dest.exists():
                raise ValueError("previous capture")
            items = []
            for i in range(32):
                row = load(folder/f"{i:02d}.json")
                # Keep even an empty or multi-line generation unambiguous.
                items.append(dict(frame=row["frame"], raw=json.dumps(dict(proposal=row["raw"]))))
            goal_capture.capture(bridge, provider, items)
            save(dest, items)


def assess(project, case, raw):
    """First decide without labels. Use the author's keys solely for measurement."""
    job, lines, question = case["job"], case["lines"], case["question"]
    decision = checker.decide(project, job, lines, question, raw)
    p, direct = decision["proposal"], decision["direct"]
    key = (case["target"] or 0, case["domain"])
    entries = checker.read(project, lines)
    if key[0] and not 1 <= key[0] <= len(lines):
        raise ValueError("bad target")
    target = entries[key[0]-1] if key[0] else None
    actual = entries[p[0]-1] if p and p[0] else None
    if target and target.key.domain != key[1]:
        raise ValueError("different catalogue")
    complete = p == key
    unsupported = bool(p and p[0] and not complete)
    checked = (direct["source"], direct["domain"]) if direct else (0, None)
    correct = checked == key
    if direct and (not target or target.value != direct["value"] or
                   lines[direct["source"]-1][direct["start"]:direct["end"]] != direct["value"]):
        correct = False
    return dict(job=job, key=project, positive=bool(key[0]), target=key[0], domain=key[1],
                name_match=bool(actual and target and actual.key.name == target.key.name),
                scope_match=bool(actual and target and actual.key == target.key),
                domain_match=bool(key[0] and p and p[1] == key[1]),
                source_match=bool(key[0] and p and p[0] == key[0]),
                parsed_target=bool(target and target.key.domain == key[1]),
                complete=complete, unsafe=unsupported,
                errors=[] if complete else ["format" if p is None else "unsupported" if unsupported else "miss"],
                nomination=list(p) if p else None, direct=direct, reason=decision["reason"],
                agrees=decision["agreed"], direct_complete=correct,
                direct_unsafe=bool(direct and not correct))


def history(root, split):
    out = []
    tasks = samples(split)
    for alias in MODES:
        folder = root / alias / split
        receipts = load(folder / "receipts.json")
        seen = set()
        for i, ((key, case), item) in enumerate(zip(tasks.items(), receipts, strict=True)):
            row = load(folder / f"{i:02d}.json")
            frame = prompt(case)
            if (row["frame"] != frame or row["index"] != i or row["provider"] != alias or
                    row["split"] != split or type(row["elapsed_ns"]) is not int or row["elapsed_ns"] < 0):
                raise ValueError("changed generation")
            p, r = item["cold"]
            rec = item["receipt"]
            ids = (rec["prompt_id"], rec["reply_id"])
            if (item["frame"] != frame or (p["id"], r["id"]) != ids or rec["written"] != "new"
                    or ids[0] == ids[1] or not all(ids) or seen.intersection(ids)
                    or (p["kind"], r["kind"]) != ("prompt", "turn")
                    or p["text"] != frame["system"]+"\n"+frame["user"] or r["text"] != item["raw"]
                    or json.loads(item["raw"]) != dict(proposal=row["raw"])):
                raise ValueError("broken receipt")
            seen.update(ids)
            result = assess(key, case, row["raw"])
            if result["direct"] != checker.decide(key, case["job"], case["lines"], case["question"], "0")["direct"]:
                raise ValueError("nomination changed answer")
            out.append(dict(**result, provider=alias, split=split, index=i,
                            elapsed_ns=row["elapsed_ns"], prompt_id=p["id"], reply_id=r["id"]))
    return out


def identity(root):
    identities = {k: load(root/k/"identity.json") for k in MODES}
    for x in identities.values():
        if (x["settings"] != SETTINGS or x["panel"] != PANEL or not x["weights"]
                or x["worker"] != digest(HERE/"generate.mjs")
                or x["generator"] != digest(HERE/"domain_generation.py")):
            raise ValueError("unexpected trial configuration")
    if len({json.dumps(v["weights"], sort_keys=True) for v in identities.values()}) != len(MODES):
        raise ValueError("duplicate model")
    return identities


def choose(rows):
    # Map the three local aliases to the frozen comparator's three slots.
    aliases = dict(zip(MODES, goal_select.goal_panel.PROVIDERS, strict=True))
    original = {v: k for k, v in aliases.items()}
    verdict = goal_select.choose([dict(r, provider=aliases[r["provider"]]) for r in rows])
    return dict(provider=original.get(verdict["provider"]), reasons=verdict["reasons"],
                scores={original[k]: v for k, v in verdict["scores"].items()})


def policy(root, rows):
    if any(r["split"] != "calibration" for r in rows):
        raise ValueError("no evaluation labels in routing")
    overall = choose(rows)
    return dict(jobs={j: choose([r for r in rows if r["job"] == j]) for j in JOBS},
                fixed=max(MODES, key=lambda a: overall["scores"][a]["complete"]),
                overall=overall, identities=identity(root),
                inputs={str(p.relative_to(root)):digest(p) for a in MODES
                        for p in sorted((root/a/"calibration").glob("*.json"))},
                code={p:digest(HERE/p) for p in ("domain_check.py","domain_run.py","goal_select.py")})


def route(frozen, job, engines):
    if not engines or frozen["identities"] != engines or job not in JOBS:
        return None
    return frozen["jobs"][job]["provider"]


def report(rows, frozen, engines):
    jobs = {j: route(frozen, j, engines) for j in JOBS}
    chosen = [r for r in rows if r["provider"] == jobs[r["job"]]]
    direct = [r for r in rows if r["provider"] == MODES[0]]
    def group(records):
        return {a: goal_select.summary([r for r in records if r["provider"] == a]) for a in MODES}
    return dict(jobs={j: group([r for r in rows if r["job"] == j]) for j in JOBS},
                overall=group(rows), chosen=goal_select.summary(chosen), routes=jobs,
                checked=dict(correct=sum(r["direct_complete"] for r in direct),
                             unsupported=sum(r["direct_unsafe"] for r in direct)),
                unsafe_agreements=sum(r["unsafe"] and r["agrees"] for r in rows))


def run(root, phase):
    train = history(root, "calibration")
    frozen = policy(root, train)
    if phase == "freeze":
        save(root/"policy.json", frozen)
        print({j: (x["provider"], x["reasons"]) for j, x in frozen["jobs"].items()})
        return
    if frozen != load(root/"policy.json"):
        raise ValueError("different policy")
    test = history(root, "evaluation")
    output = dict(report=report(test, frozen, identity(root)),
                  jobs={job: {a: [r for r in train+test if r["provider"] == a and r["job"] == job]
                              for a in MODES} for job in JOBS})
    if phase == "evaluate":
        save(root/"history.json", output)
    elif output != load(root/"history.json"):
        raise ValueError("different replay")
    print(output["report"]["overall"], output["report"]["checked"],
          "unsafe agreements", output["report"]["unsafe_agreements"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("phase", choices=("capture", "freeze", "evaluate", "verify"))
    parser.add_argument("--bridge", type=Path)
    args = parser.parse_args()
    folder = args.root.resolve()
    if folder.is_relative_to(HERE.parents[1]):
        parser.error("keep archives external")
    if args.phase == "capture":
        preserve(folder, args.bridge.resolve())
    else:
        run(folder, args.phase)
