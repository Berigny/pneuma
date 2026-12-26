"""Compare the original paired fallback with withholding outside its list.

    python3 -I spikes/assistant-eval/silence_report.py DIR

DIR holds matching trial-S-P.jsonl and plain-S-P.jsonl for seeds 47 and 1
at 92 and 276 periods. This is a projection over existing results. The
live reader and its new questions are in tests/silence.rs.
"""

import hashlib
import json
import sys
from collections import Counter
from pathlib import Path


RUNS = ((47, 92), (47, 276), (1, 92), (1, 276))
ARM = "paired-held"
METRICS = (
    "positive", "hit", "wrong", "controls", "false", "stale",
    "closed", "tainted probes", "tainted items", "tokens",
)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path, format_name):
    raw = path.read_bytes()
    rows = [json.loads(line) for line in raw.splitlines()]
    require(rows and rows[0].get("t") == "header", f"{path}: missing header")
    require(rows[0].get("format") == format_name, f"{path}: wrong format")
    return raw, rows


def index(rows, kind, key, arm=None):
    found = {}
    for row in rows:
        if row["t"] == kind and (arm is None or row.get("arm") == arm):
            ident = row[key]
            require(ident not in found, f"duplicate {kind} {ident} for {arm}")
            found[ident] = row
    return found


def decisions(probes, placement, hits, turn_times):
    """Use the existing question list's placement at each cut.

    The harness writes a paired line only after the question text matches
    its list. The visible ordinary hits of an unplaced question provide no
    checked pairing, so this projection withholds that whole answer.
    """
    require(placement <= probes.keys(), "placement has an unknown probe")
    require(hits.keys() == probes.keys(), "expected a trace for each probe")
    keep = {}
    for ident, (question, cut) in probes.items():
        require(bool(question), f"{ident}: missing question text")
        for turn in hits[ident]:
            at = turn_times.get(turn)
            require(at is not None and at < cut,
                    f"{ident}: hit has no visible turn at the cut")
        keep[ident] = ident in placement
    return keep


def measure(counts, key, answer):
    positive = bool(key["must"])
    counts["positive"] += positive
    counts["controls"] += not positive
    if answer is not None:
        empty = answer["empty"]
        counts["hit"] += answer["hit"]
        counts["wrong"] += positive and not answer["hit"] and not empty
        counts["false"] += not positive and not empty
        counts["stale"] += bool(answer["stale"])
        counts["closed"] += bool(answer["closed"])
        counts["tainted probes"] += answer["tainted"] > 0
        counts["tainted items"] += answer["tainted"]
        counts["tokens"] += answer["tokens"]


def compare(directory, seed, periods):
    suffix = f"{seed}-{periods}.jsonl"
    raw_trial, trial = read(directory / f"trial-{suffix}", "pneuma-assistant-eval-run/0")
    raw_plain, plain = read(directory / f"plain-{suffix}", "pneuma-assistant-eval-person/0")
    require(trial[-1].get("t") == "size", f"{suffix}: incomplete trial")
    plain_hash = hashlib.sha256(raw_plain).hexdigest()
    for header in (plain[0], trial[0]["params"]):
        require((header["seed"], header["periods"]) == (seed, periods), f"{suffix}: wrong history")
    person = trial[0]["person"]
    require(person["sha256"] == plain_hash and person["bytes"] == len(raw_plain),
            f"{suffix}: trial and plain inputs differ")

    probes = {
        ident: (row["text"], row["at"])
        for ident, row in index(plain, "probe", "id").items()
    }
    hits = {
        ident: [hit.get("turn") for hit in row["hits"]]
        for ident, row in index(trial, "trace", "probe", "vault").items()
    }
    placement = set(index(trial, "paired", "probe", ARM))
    turn_times = {ident: row["at"] for ident, row in index(plain, "turn", "id").items()}
    keep = decisions(probes, placement, hits, turn_times)

    keys = index(plain, "key", "probe")
    paired = index(trial, "result", "probe", ARM)
    fallback = index(trial, "result", "probe", "vault")
    require(probes.keys() == keys.keys() == paired.keys() == fallback.keys(),
            f"{suffix}: unmatched probes, keys or results")
    counts = {group: (Counter(), Counter()) for group in ("all", "listed", "out of list")}
    for ident, retained in keep.items():
        answer, key = paired[ident], keys[ident]
        require(answer["must"] == key["must"] and answer["abstain"] == key["abstain"],
                f"{suffix}/{ident}: result and key differ")
        if not retained:
            ordinary = fallback[ident]
            require(all(answer[k] == v for k, v in ordinary.items() if k != "arm"),
                    f"{suffix}/{ident}: paired fallback differs from ordinary recall")
        for group in ("all", "listed" if retained else "out of list"):
            before, after = counts[group]
            measure(before, key, answer)
            measure(after, key, answer if retained else None)
    return counts, hashlib.sha256(raw_trial).hexdigest(), plain_hash


def report(directory):
    runs = [(seed, periods, *compare(directory, seed, periods)) for seed, periods in RUNS]
    totals = {group: (Counter(), Counter()) for group in ("all", "listed", "out of list")}
    print("| Seed | Periods | Out-of-list probes | False responses | Tainted probes | Tainted items |")
    print("|---:|---:|---:|---:|---:|---:|")
    hashes = []
    for seed, periods, counts, trial_hash, plain_hash in runs:
        hashes.append((seed, periods, trial_hash, plain_hash))
        before, _ = counts["out of list"]
        print(f"| {seed} | {periods} | {before['positive'] + before['controls']} | "
              f"{before['false']} | {before['tainted probes']} | {before['tainted items']} |")
        for group, arms in counts.items():
            for total, arm in zip(totals[group], arms):
                total.update(arm)
    print()
    print("| Scope | Reader | " + " | ".join(METRICS) + " |")
    print("|---|---|" + "---:|" * len(METRICS))
    for group, arms in totals.items():
        for name, values in zip(("ordinary fallback", "withhold outside list"), arms):
            print(f"| {group} | {name} | " + " | ".join(str(values[k]) for k in METRICS) + " |")
    before, after = totals["all"]
    print(f"\nControl false responses: {before['false']}/{before['controls']} to "
          f"{after['false']}/{after['controls']}")
    print(f"False responses prevented: {before['false'] - after['false']}")
    print(f"Tainted items withheld: {before['tainted items'] - after['tainted items']}")
    print(f"Correct answers lost: {before['hit'] - after['hit']}")
    for seed, periods, trial_hash, plain_hash in hashes:
        print(f"{seed}/{periods} trial SHA-256 {trial_hash} plain SHA-256 {plain_hash}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: silence_report.py DIR")
    try:
        report(Path(sys.argv[1]))
    except (OSError, ValueError) as error:
        sys.exit(f"silence_report.py: {error}")
