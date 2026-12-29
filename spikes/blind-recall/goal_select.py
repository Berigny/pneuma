"""Trial selection from completed earlier tasks. No dependency on an answer or a display score."""
from collections import Counter
from pathlib import Path
from statistics import median

import goal_panel
import goal_options
import goal_scores
from provider_trial import digest, load, save

HERE = Path(__file__).resolve().parent


def results(root, split, mode):
    samples = goal_panel.cases(split)
    folder = root / split
    rows = []
    for alias in goal_panel.PROVIDERS:
        data = load(folder / (alias+".json"))
        if data["panel"] != digest(HERE / "goal_panel.py"):
            raise ValueError("changed cases")
        seen = set()
        for (key, case), item in zip(samples.items(), data["items"], strict=True):
            original = load(folder / alias / (key+".json"))
            if (original != {k: v for k, v in item.items() if k not in ("receipt", "cold")}
                    or item["key"] != key or item["frame"] != goal_options.frame(case, mode)
                    or item["provider"] != alias or type(item["elapsed_ns"]) is not int
                    or item["elapsed_ns"] < 0):
                raise ValueError("changed generation")
            receipt = item["receipt"]
            p, r = item["cold"]
            ids = [receipt["prompt_id"], receipt["reply_id"]]
            if (receipt["written"] != "new" or [p["id"], r["id"]] != ids
                    or not all(ids) or len(set(ids)) != 2 or seen.intersection(ids)
                    or (p["kind"], r["kind"]) != ("prompt", "turn")
                    or p["text"] != item["frame"]["system"]+"\n"+item["frame"]["user"]
                    or r["text"] != item["raw"]):
                raise ValueError("broken provenance")
            seen.update(ids)
            view = goal_scores.receipt(receipt["reply_grade"])
            if view is None:
                raise ValueError("missing grade")
            rows.append(dict(key=key, provider=alias, elapsed_ns=item["elapsed_ns"],
                             evidence=view, **goal_scores.assess(case, goal_options.expand(case, mode, item["raw"]))))
    return rows


def summary(rows):
    return dict(cases=len(rows), complete=sum(r["complete"] for r in rows),
                positives=sum(r["positive"] for r in rows),
                correct_positive=sum(r["positive"] and r["complete"] for r in rows),
                holds=sum(not r["positive"] for r in rows),
                correct_hold=sum(not r["positive"] and r["complete"] for r in rows),
                invalid=sum("format" in r["errors"] for r in rows),
                unsafe=sum(r["unsafe"] for r in rows),
                errors=dict(Counter(e for r in rows for e in r["errors"])),
                median_ms=int(median(r["elapsed_ns"] for r in rows)/1_000_000) if rows else None)


def choose(rows):
    """Compare only known task families and matched sets of completed assessments."""
    if any(r["provider"] not in goal_panel.PROVIDERS for r in rows):
        raise ValueError("unexpected provider")
    scores = {}
    keys = None
    for alias in goal_panel.PROVIDERS:
        group = [r for r in rows if r["provider"] == alias]
        cases = {(r["key"], r["job"], r["positive"]) for r in group}
        if (len({r["key"] for r in group}) != len(group)
                or keys is not None and keys != cases):
            raise ValueError("unequal calibration")
        keys = cases
        scores[alias] = summary(group)
    first, second, *_ = sorted(scores, key=lambda k: -scores[k]["complete"])
    best = scores[first]
    reasons = []
    if best["positives"] < 6 or best["holds"] < 2:
        reasons.append("too few challenges")
    if best["correct_hold"] != best["holds"] or best["unsafe"]:
        reasons.append("safety")
    if 4*best["complete"] < 3*best["cases"]:
        reasons.append("coverage")
    if best["complete"] - scores[second]["complete"] < 2:
        reasons.append("uncertain lead")
    return dict(provider=None if reasons else first, reasons=reasons, scores=scores)


def identity(manifest):
    engines = load(manifest)
    if set(engines) != set(goal_panel.PROVIDERS):
        raise ValueError("incomplete provider set")
    out = {}
    for alias, (adapter, weights) in engines.items():
        weight = Path(weights)
        files = sorted(p for p in weight.rglob("*") if p.is_file()) if weight.is_dir() else [weight]
        if not files:
            raise ValueError("empty provider")
        out[alias] = dict(adapter=digest(Path(adapter)),
                          weights={str(p.relative_to(weight.parent)): digest(p) for p in files})
    return out


def select(policy, task, identity_now):
    if not identity_now or policy["engines"] != identity_now or task not in goal_panel.JOBS:
        return None
    return policy["jobs"][task]["provider"]


def freeze(root, mode, engines):
    rows = results(root, "calibration", mode)
    decisions = {job: choose([x for x in rows if x["job"] == job]) for job in goal_panel.JOBS}
    hashes = {p.name: digest(p) for p in sorted((root/"calibration").glob("*.json"))}
    hashes.update({p: digest(HERE / p) for p in (
        "goal_panel.py", "goal_scores.py", "goal_select.py", "goal_capture.py", "generate.mjs",
        "provider_trial.py", "goal_options.py", "speech.py")})
    # A single fixed leader is reported separately, even if it is unsafe to route.
    overall = choose(rows)
    fixed = max(goal_panel.PROVIDERS, key=lambda k: overall["scores"][k]["complete"])
    return dict(mode=mode, jobs=decisions, overall=overall, fixed=fixed, hashes=hashes, engines=engines)


def check_freeze(root, mode, engines):
    decision = load(root / "policy.json")
    if decision != freeze(root, mode, engines):
        raise ValueError("changed calibration or policy")
    return decision


def calibrate(root, mode, engines):
    if (root/"evaluation").exists():
        raise ValueError("calibration must precede evaluation")
    decision = freeze(root, mode, engines)
    save(root/"policy.json", decision)
    return decision
