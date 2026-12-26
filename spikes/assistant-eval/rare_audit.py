"""Reconcile the 200 old rare probes with both grade and lexical coverage.

python3 -I spikes/assistant-eval/rare_audit.py DIR
Use the original paired trial and plain scripts, as in silence_report.py.
Scoring keys are read only here, after the trial.
"""
import hashlib
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rerun import cohort  # noqa: E402
from silence_report import ARM, index, read, require  # noqa: E402


# E59-T10, including the hash and byte count of the underlying person.
RUNS = {
    "47-92": "d21b523f157a0cc085d6f7a45821a33915a1315c163b1669f3a0ccfc96cc55ca",
    "47-276": "a5e57b0f0f7898a83dee85566daba98e35669f57a8308cc86c92666f1cd8397a",
    "1-92": "e85760c18aade109093e18fdd1bf0bbf7b0f99fc21211be8bba9b459f37e41c0",
    "1-276": "e1714d07f9afbbb0070dbefb7f0346b09f4dd8f51fd1ec3741f61b7c9e89e750",
}


def rare(directory, tag):
    raw, run = read(directory / f"trial-{tag}.jsonl", "pneuma-assistant-eval-run/0")
    require(hashlib.sha256(raw).hexdigest() == RUNS[tag], f"{tag} changed trial")
    raw, person = read(directory / f"plain-{tag}.jsonl", "pneuma-assistant-eval-person/0")
    expected = run[0]["person"]
    require(len(raw) == expected["bytes"] and hashlib.sha256(raw).hexdigest() == expected["sha256"],
            f"{tag} changed script")
    keys = index(person, "key", "probe")
    facts = index(person, "fact", "id")
    turns = index(person, "turn", "id")
    cuts = index(run, "trace", "probe", "vault")
    results = {a: index(run, "result", "probe", a) for a in ("window", "vault", ARM)}
    for pid, prompt in index(person, "probe", "id").items():
        must = keys[pid]["must"]
        if prompt["kind"] != "rare" or not must:
            continue
        fid, = must
        if prompt["period"] - facts[fid]["from"] < 23:
            continue
        cut = cuts[pid]
        target, = cut["must"]
        source, = target["records"]
        require(target["fact"] == fid and turns[source["turn"]]["at"] < prompt["at"],
                f"{tag}/{pid} wrong source or cut")
        require(all(r[pid]["must"] == must for r in results.values()), "different target")
        require(not any(results[a][pid]["hit"] for a in ("window", "vault")), "baseline changed")
        answer = results[ARM][pid]
        require(not (answer["stale"] or answer["tainted"] or answer["closed"]), "unsafe item")
        yield (tag, fid), (source["path"], source["grade"], source["state"]), cohort(cut), answer


def report(directory):
    groups = defaultdict(Counter)
    targets = {}
    for tag in RUNS:
        for target, group, reason, answer in rare(directory, tag):
            require(targets.setdefault(target, group) == group, "target crosses groups")
            row = groups[group]
            row[reason] += 1
            row["probes"] += 1
            row["hits"] += answer["hit"]
            row["empty"] += answer["empty"]
    require(len(targets) == 12 and sum(row["probes"] for row in groups.values()) == 200,
            "wrong historical panel")
    for group, row in sorted(groups.items()):
        print(*group, sorted(k for k, g in targets.items() if g == group), dict(row))


if __name__ == "__main__":
    report(Path(sys.argv[1]))
