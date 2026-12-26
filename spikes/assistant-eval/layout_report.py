"""Join the four E59-T07 measurements to the frozen comparison runs.

Arguments are the measurement folder, the E59-T10 paired folder and
the E52/E59 baseline folder. See the assistant eval README for commands.
"""
import hashlib
import json
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from order_report import rate  # noqa: E402
from paired_report import RUNS, rerun  # noqa: E402
from rerun import require  # noqa: E402

READERS = ("vault", "window", "brief", "all-six", "word-order", "stated-replace",
           "paired", "paired-held", "shipped-brief", "ranged-brief")


def results(rows, arm):
    selected = [r for r in rows if r.get("arm") == arm and r["t"] == "result"]
    lookup = {r["probe"]: r for r in selected}
    require(len(lookup) == len(selected) and lookup, f"missing or repeated {arm} result")
    return lookup


def sample(lines, ids, costs):
    out = []
    for probe in ids:
        key, count, matches, placed, prepare, scan = next(lines).split()
        require(key == "scan" and int(matches) <= int(count), "scan")
        group = "listed" if int(placed) else "unlisted"
        for label, value in zip(("rows", "matches", "prepare", "scan"), (count, matches, prepare, scan)):
            costs[group, label].append(int(value))
        names = set()
        for _ in range(3):
            key, name, size, build, query = next(lines).split()
            require(key == "layout", "missing layout")
            names.add(name)
            for label, value in zip(("bytes", "build", "lookup"), (size, build, query)):
                costs[group, f"{name}-{label}"].append(int(value))
        require(names == {"axes", "tree", "columns"}, "layout coverage")
        for arm in ("shipped-brief", "ranged-brief"):
            key, rows, postings, selected, build, flat, ranged, added, select = next(lines).split()
            require(key == "brief" and rows == selected, "different candidate lists")
            require(arm == "ranged-brief" or int(added) == 0, "unexpected range")
            for label, value in zip(("rows", "postings", "build", "flat", "ranged", "added", "select"),
                                    (rows, postings, build, flat, ranged, added, select)):
                costs[arm, label].append(int(value))
        for arm in ("shipped-brief", "ranged-brief"):
            key, data = next(lines).split(" ", 1)
            row = json.loads(data)
            require(key == "scored" and row["probe"] == probe and row["arm"] == arm, "misaligned score")
            out.append(row)
    require(next(lines, None) is None, "trailing measurements")
    return out


def load(measure, paired, baseline, tag, costs):
    raw = (measure / f"measure-{tag}.jsonl").read_bytes()
    require(raw.startswith((paired / f"trial-{tag}.jsonl").read_bytes()), "paired replay drift")
    rows = [json.loads(b) for b in raw.splitlines()]
    plain = (paired / f"plain-{tag}.jsonl").read_bytes()
    require(hashlib.sha256(plain).hexdigest() == rows[0]["person"]["sha256"], "person drift")
    script = [json.loads(b) for b in plain.splitlines()]
    questions = {p["id"]: p for p in script if p["t"] == "probe"}
    facts = {p["id"]: p for p in script if p["t"] == "fact"}
    for name, arms in [("matrix", ("brief", "all-six")), ("order", ("word-order",))]:
        archive = [json.loads(b) for b in (baseline / f"{name}-{tag}.jsonl").read_bytes().splitlines()]
        require(archive[0]["person"] == rows[0]["person"], "different inputs")
        for arm in arms:
            require(results(rows, arm) == results(archive, arm), f"changed {arm} answer")
    with (measure / f"cost-{tag}.txt").open(encoding="utf8") as stream:
        rows.extend(sample(iter(stream), questions, costs))
    arms = {name: results(rows, name) for name in READERS}
    require(all(r.keys() == questions.keys() for r in arms.values()), "different probe set")
    eligible, = [r["of"] for r in rows if r["t"] == "measure" and r["arm"] == "vault"
                 and r["group"] == "all" and r["measure"] == "stale"]
    costs["cohort", "has-alternative"].append(eligible)
    for pid, p in questions.items():
        answers = {k: a[pid] for k, a in arms.items()}
        base = answers["vault"]
        require(all(r["must"] == base["must"] and r["abstain"] == base["abstain"]
                    for r in answers.values()), "scoring key changed")
        rare = (p["kind"] == "rare" and bool(base["must"]) and
                p["period"] >= facts[base["must"][0]]["from"] + 23)
        yield p["words"] == "paraphrase", rare, answers


def report(measure, paired, baseline):
    costs = defaultdict(list)
    panel = []
    for seed, periods in RUNS:
        rerun.read(paired, seed, periods)  # pin the first-run bytes and cohorts
        panel.extend(load(measure, paired, baseline, f"{seed}-{periods}", costs))
    require(len(panel) == 1410 and sum(r for _, r, _ in panel) == 200, "wrong histories")
    known = sum(costs["cohort", "has-alternative"])
    require(known == 202, "different stale cohort")
    print("Reader | Hits | Paraphrase | Rare 3m | False | Stale | Closed | Tainted | Precise | Tokens")
    for reader in READERS:
        rows = [a[reader] for _, _, a in panel]
        def tally(field, probes):
            return rate(sum(bool(r[field]) for r in probes), len(probes))
        pos = [r for r in rows if r["must"]]
        controls = [r for r in rows if r["abstain"]]
        print(" | ".join([reader, tally("hit", pos),
              tally("hit", [a[reader] for p, _, a in panel if p and a[reader]["must"]]),
              tally("hit", [a[reader] for _, rare, a in panel if rare]),
              rate(sum(not r["empty"] for r in controls), len(controls)),
              rate(sum(bool(r["stale"]) for r in rows), known),
              *(tally(k, rows) for k in ("closed", "tainted")),
              rate(sum(r["items"] and r["items"] == r["needed"] for r in pos), len(pos)),
              str(sum(r["tokens"] for r in rows))]))
    print("Reader | Quiet controls | Empty positives | Stale without hit | Needed / items | Peak tokens")
    for reader in READERS:
        rows = [a[reader] for _, _, a in panel]
        controls = [r for r in rows if r["abstain"]]
        pos = [r for r in rows if r["must"]]
        print(" | ".join([reader, rate(sum(r["empty"] for r in controls), len(controls)),
              rate(sum(r["empty"] for r in pos), len(pos)),
              rate(sum(bool(r["stale"]) and not r["hit"] for r in rows), known),
              f'{sum(r["needed"] for r in rows)}/{sum(r["items"] for r in rows)}',
              str(max(r["tokens"] for r in rows))]))
    print("Brief answer digests changed",
          sum(a["shipped-brief"]["answer"] != a["ranged-brief"]["answer"] for _, _, a in panel))
    for before, after in [("vault", "word-order"), ("window", "stated-replace"),
                          ("stated-replace", "paired"), ("paired", "paired-held"),
                          ("shipped-brief", "ranged-brief")]:
        pairs = [(a[before]["hit"], a[after]["hit"]) for _, _, a in panel if a[before]["must"]]
        print(before, after, "gains", rate(pairs.count((False, True)), sum(not x for x, _ in pairs)),
              "losses", rate(pairs.count((True, False)), sum(x for x, _ in pairs)))
    print("Series metric n median p95 max sum (time in ns)")
    for (group, key), values in sorted(costs.items()):
        v = sorted(values)
        print(group, key, len(v), v[(len(v)-1)//2], v[(95*len(v)-1)//100], v[-1], sum(v))
    require(sum(costs["ranged-brief", "added"]) > 0, "no question-only rows")


if __name__ == "__main__":
    report(*map(Path, sys.argv[1:]))
