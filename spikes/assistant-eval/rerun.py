"""Summarise E52-T07 from the four matrix runs, retaining the first run's cohorts.

Run python3 -I spikes/assistant-eval/rerun.py DIR after writing off-S-P.jsonl
and trial-S-P.jsonl in DIR, with --prototype matrix --trace on the latter.
"""
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

ARMS = ("vault", "window", "prompts", "graded", "unwitnessed", "derived",
        "time", "lasting", "brief", "bridge", "all-six")
MEASURES = ("recall", "precise", "stale", "stale-only", "abstain-correct",
            "abstain-false", "closed", "tainted")
CAUSES = ("prompt", "neither", "paste", "faded", "rolled", "cut")
FIRST = Path(__file__).resolve().parents[2] / (
    "development/epics/epic-47-assistant-eval/findings/01-first-run.md")


def require(ok, why):
    if not ok:
        raise ValueError(why)


def cohort(trace):
    """A miss belongs to the best available stating record, once per probe."""
    if not trace["must"]:
        return "abstain"
    require(len(trace["must"]) == 1, "expected one required fact")
    records = trace["must"][0]["records"]
    if any(r["hit"] for r in records):
        return "hit"
    states = {r["state"] for r in records if r["terms"]}
    if not states:
        return "prompt" if any(r["said_terms"] for r in records) else "neither"
    if "in" in states:
        return "cut"
    if "faded" in states:
        return "faded"
    if "rolled-off" in states:
        return "rolled"
    require(states == {"never"} and all(r["path"] == "paste" for r in records if r["terms"]),
            "unknown miss")
    return "paste"


def read(directory, seed, periods):
    tag = f"{seed}-{periods}"
    off = (directory / f"off-{tag}.jsonl").read_bytes()
    raw = (directory / f"trial-{tag}.jsonl").read_bytes()
    marker = f"| seed {seed}, {periods} periods |"
    line, = (s for s in FIRST.read_text(encoding="utf8").splitlines() if s.startswith(marker))
    hashes = re.findall(r"[a-f0-9]{64}", line)
    require(hashlib.sha256(off).hexdigest() == hashes[0], f"{tag} baseline drift")
    parts = raw.splitlines(keepends=True)
    rows = [json.loads(s) for s in parts]
    start = next(i for i, r in enumerate(rows) if r["t"] == "prototype")
    require(raw.startswith(off) and hashlib.sha256(b"".join(parts[:start])).hexdigest() == hashes[1],
            f"{tag} trace drift")
    print(tag, hashlib.sha256(raw).hexdigest())
    traces = {r["probe"]: cohort(r) for r in rows if r["t"] == "trace"}
    for arm in ARMS:
        selected = [r for r in rows if r.get("arm") == arm]
        results = [r for r in selected if r["t"] == "result"]
        require(len(traces) == len(results) and set(traces) == {r["probe"] for r in results},
                f"{tag} {arm} missing or duplicate probe")
        counts = Counter()
        for row in results:
            group = traces[row["probe"]]
            if arm == "vault":
                require(row["hit"] == (group == "hit"), f"{tag} inconsistent hit")
            if group == "hit":
                counts["lost"] += not row["hit"]
            elif group in CAUSES:
                counts[group] += row["hit"]
                counts["base-" + group] += 1
            else:
                counts["false"] += not row["empty"]
                counts["abstain"] += 1
        for row in selected:
            if row["t"] == "measure" and row["group"] in ("all", "words:paraphrase",
                                                        "words:direct", "rare-after:3m"):
                key = row["measure"] if row["group"] == "all" else row["group"] + "/" + row["measure"]
                counts[key] += row["n"]
                counts[key + "-of"] += row["of"]
            if row["t"] == "size" and row["group"] == "all":
                counts.update({k: row[k] for k in ("items", "needed", "bytes", "tokens", "max_tokens")})
            if row["t"] == "prototype":
                counts.update({k: n for k, n in row.items() if isinstance(n, int)})
                counts["arms"] += 1
        require(counts["arms"] == int(arm not in ("vault", "window")), f"{tag} {arm} metadata")
        require(counts["recall"] == list(traces.values()).count("hit") - counts["lost"]
                + sum(counts[k] for k in CAUSES), f"{tag} {arm} cohort totals")
        require(counts["false"] + counts["abstain-correct"] == counts["abstain"],
                f"{tag} {arm} abstention totals")
        yield arm, counts


def table(counts, keys):
    print("| Arm | " + " | ".join(keys) + " |")
    print("|---|" + "---:|" * len(keys))
    for arm in ARMS:
        print("| " + arm + " | " + " | ".join(str(counts[arm][key]) for key in keys) + " |")
    print()


def report(directory):
    totals = {arm: Counter() for arm in ARMS}
    for seed in (47, 1):
        for periods in (92, 276):
            for arm, counts in read(directory, seed, periods):
                peak = max(totals[arm]["max_tokens"], counts["max_tokens"])
                totals[arm].update(counts)
                totals[arm]["max_tokens"] = peak
    base = totals["vault"]
    require([base["base-" + c] for c in CAUSES] == [190, 27, 192, 141, 52, 93],
            "the first run's miss cohorts changed")
    require((base["recall"], base["recall-of"], totals["window"]["recall"],
             base["false"], base["abstain"]) == (351, 1046, 618, 213, 364), "wrong baseline")
    print()
    table(totals, MEASURES)
    table(totals, ("words:direct/recall", "words:paraphrase/recall", "rare-after:3m/recall",
                   "false", "tokens", "max_tokens", "items", "needed", "bytes"))
    table(totals, CAUSES + ("lost",))
    table(totals, ("turns_checked", "derived", "from_paste", "served_facts",
                   "copies", "attached", "standalone", "attempts"))
    print("Denominators", {key: value for key, value in base.items() if key.endswith("-of")
                           and ("/" not in key or key.endswith("/recall-of"))})


if __name__ == "__main__":
    report(Path(sys.argv[1]))
