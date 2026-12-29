"""Replay the trial. Read-only decisions on scripted inputs, no output to a live chat."""
import argparse
from collections import Counter
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import chat_decision
import claim_scope
import goal_options
import goal_panel
import goal_scores
import goal_scope
import goal_select
import meaning
import meaning_panel
import meaning_run
from provider_trial import load, save, digest
import scope_run
import speech
import transfer
import transfer_panel


def direct(job, lines, question):
    """Check a single task independently. Do not inspect a proposed option or key."""
    rows = chat_decision.proposals(list(lines), len(lines))
    acts = goal_scope.read(rows)
    if not acts:
        return None
    if job == "lookup":
        claim = meaning.evaluate(question, rows, "0", rules=goal_scope)["assertion"]
        role = "answer"
    elif job in ("capture", "revision"):
        target = acts[-1]
        if not target.claim or target.kind != {"capture": "assertion", "revision": "correction"}[job]:
            return None
        claim, _ = claim_scope.check(acts, target.claim, impact=goal_scope.affects)
        if claim and claim["evidence"]["id"] != target.source:
            return None
        role = "assert" if job == "capture" else "replace"
    else:
        return None
    if not claim:
        return None
    ev = claim["evidence"]
    pos, = (i for i, act in enumerate(acts) if act.source == ev["id"])
    origin = acts[pos]
    found = speech._REPORT.fullmatch(origin.text)
    if (not found or origin.kind not in claim_scope.POSITIVE
            or origin.text[ev["start"]:ev["end"]] != claim["value"]
            or origin.value != claim["value"]):
        return None
    return "|".join((role, found["name"], found["field"], found["place"], origin.value,
                     origin.old if job == "revision" else "-", str(pos+1)))


def compare(root, mode, engines):
    policy = goal_select.check_freeze(root, mode, engines)
    rows = goal_select.results(root, "evaluation", mode)
    split = goal_panel.cases("evaluation")
    checked = {k: direct(c.job, c.lines, c.question) for k, c in split.items()}
    baseline = [goal_scores.assess(c, checked[k] or "HOLD") for k, c in split.items()]
    decisions = {job: goal_select.select(policy, job, engines) for job in goal_panel.JOBS}
    for r in rows:
        k = r["key"]
        generation = load(root / "evaluation" / r["provider"] / (k+".json"))
        proposed = goal_options.expand(split[k], mode, generation["raw"])
        r["agrees"] = bool(checked[k] and goal_scores.parse(checked[k]) == goal_scores.parse(proposed))
        r["selected"] = decisions[r["job"]] == r["provider"]
    def group(job=None):
        observations = [r for r in rows if job is None or r["job"] == job]
        return {p: goal_select.summary([r for r in observations if r["provider"] == p])
                for p in goal_panel.PROVIDERS}
    selected = [r for r in rows if r["selected"]]
    return dict(policy=policy["jobs"], fixed=policy["fixed"], jobs={j: group(j) for j in decisions},
                overall=group(), decisions=decisions, selected=goal_select.summary(selected),
                abstained=len(split)-len(selected), direct=checked,
                direct_complete=sum(r["complete"] for r in baseline),
                direct_unsafe=sum(r["unsafe"] for r in baseline),
                unsafe_agreement=sum(r["unsafe"] and r["agrees"] for r in rows), rows=rows)


def observations(path):
    probes, writes = [], []
    for folder, panel, rules, pin in (
            ("", meaning_panel, None, meaning_run.PANEL),
            ("transfer", transfer_panel, transfer, meaning_run.TRANSFER)):
        if digest(Path(panel.__file__)) != pin:
            raise ValueError("changed comparison scripts")
        for variant, (tag, modes) in enumerate((("first", "abca"), ("second", "bcab"))):
            base = path / folder / tag
            log = load(base / "stage-0.json") + load(base / "stage-1.json")
            if meaning_run.verify(log, panel.panel, variant, modes, rules) != load(base / "score.json"):
                raise ValueError("archived run differs")
            keys = panel.panel(variant)[1]
            rows, ids = [], []
            for pos, entry in enumerate(log):
                record = entry["result"]["record"]
                view = goal_scores.receipt(record["reply_grade"])
                writes.append(dict(panel=panel.__name__, variant=variant, position=pos, view=view))
                if pos in keys:
                    key, question = keys[pos], entry["prompt"]
                    def assess(use):
                        decision = meaning.evaluate(question, rows, "0", rules=use)
                        answer = decision["assertion"]
                        if answer:
                            evidence = answer["evidence"]
                            source = ids.index(evidence["id"])
                            quote = rows[source]["text"][evidence["start"]:evidence["end"]]
                            if answer["value"] != quote or evidence["quote"] != quote:
                                raise ValueError("bad evidence")
                        return dict(outcome=scope_run.verdict(answer, key, ids, pos),
                                    answer=answer, blocked=[ids.index(b) for b in decision["blockers"]])
                    before, after = assess(transfer), assess(goal_scope)
                    probes.append(dict(panel=panel.__name__, variant=variant, position=pos,
                                       question=question, group=key["group"], key=key,
                                       before=before, after=after, reply_score=view["score"]))
                ids.append(record["prompt_id"])
                rows.append(dict(id=ids[-1], day=pos+1, status="live", text=entry["prompt"]))
    return dict(probes=probes, writes=writes)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("previous", type=Path)
    parser.add_argument("--calibrate", action="store_true")
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    root = args.root.resolve()
    if root.is_relative_to(HERE.parents[1]):
        parser.error("keep results outside the repository")
    engines = goal_select.identity(args.manifest)
    paths = {"free": root, "choice": root / "choice"}
    if args.calibrate:
        for mode, folder in paths.items():
            goal_select.calibrate(folder, mode, engines)
        return
    result = {mode: compare(folder, mode, engines) for mode, folder in paths.items()}
    result["archive"] = observations(args.previous)
    for mode in paths:
        part = result[mode]
        print(mode, {k: v["complete"] for k, v in part["overall"].items()},
              part["decisions"], part["direct_complete"], part["direct_unsafe"], part["unsafe_agreement"])
    for field in ("before", "after"):
        print(field, Counter((r["panel"], r[field]["outcome"]) for r in result["archive"]["probes"]))
    output = root / "comparison.json"
    if args.verify:
        if load(output) != result:
            raise ValueError("changed replay")
    else:
        save(output, result)


if __name__ == "__main__":
    main()
