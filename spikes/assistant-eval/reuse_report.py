"""E64-T99. Reconstruct unchanged-head groups in the pinned synthetic trial.

python3 -I spikes/assistant-eval/reuse_report.py DIR [LOCAL_TIMING_LOG]
See findings/99-finalise.md for the optional release measurement.
"""
from collections import Counter, defaultdict
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rare_audit import RUNS  # noqa: E402
from silence_report import index, require  # noqa: E402


def count(directory):
    histogram = Counter()
    unique = attempts = 0
    for tag, digest in RUNS.items():
        data = (directory / f"trial-{tag}.jsonl").read_bytes()
        require(hashlib.sha256(data).hexdigest() == digest, "changed trial")
        trial = [json.loads(line) for line in data.splitlines()]
        script = (directory / f"plain-{tag}.jsonl").read_bytes()
        require(hashlib.sha256(script).hexdigest() == trial[0]["person"]["sha256"], "changed script")
        questions = [json.loads(line) for line in script.splitlines()]
        cuts = index(trial, "trace", "probe", "vault")
        seen = set()
        groups = Counter()
        period = None
        head = 0
        for q in questions:
            if q["t"] != "probe":
                continue
            if q["period"] != period:
                period = q["period"]
                head = 0
            groups[period, head] += 1
            hits = frozenset(h["record"] for h in cuts[q["id"]]["hits"])
            # Fixed caller. Use identity depends on time and the set of hit IDs.
            # Each read precedes the possible append. Split at period boundaries.
            key = q["at"], hits
            if key not in seen:
                seen.add(key)
                head += 1
        vault, = (r for r in trial if r["t"] == "vault")
        n = sum(groups.values())
        require(n == len(cuts) == vault["use_facts"] and vault["refused_recalls"] == 0, "missing probes")
        print(tag, n, len(seen), len(groups), sorted(Counter(groups.values()).items()))
        unique += len(seen)
        attempts += n
        histogram.update(groups.values())
    print(attempts, unique, attempts - unique, sum(histogram.values()), sorted(histogram.items()))
    require(attempts == 1410 and unique == 564 and sum(histogram.values()) == 646,
            "historical counts changed")
    return histogram


def weighted(histogram, path):
    """Weight total batch time before computing per-read cost across rounds."""
    data = defaultdict(dict)
    for line in path.read_text().splitlines():
        if not line.startswith("weighted,"):
            continue
        _, size, mix, reads, period, arm, ns = line.split(",")
        cell = data[int(size), mix, int(arm)]
        key = int(period), int(reads)
        require(key not in cell and int(ns) > 0, "invalid sample")
        cell[key] = int(ns)
    denominator = sum(r * n for r, n in histogram.items())
    require(len(data) == 18, "expected three sizes, two mixes and three readers")
    for size in (99, 10000, 50000):
        for mix in ("selective", "stress"):
            for arm, name in enumerate(("scan", "smallest", "two_keys")):
                cell = data[size, mix, arm]
                require(len(cell) == 24 * len(histogram), "incomplete timing cell")
                times = sorted(sum(cell[i, r] * n for r, n in histogram.items())
                               / (1000 * denominator) for i in range(24))
                print(size, mix, name, round(times[11], 2), round(times[22], 2))


if __name__ == "__main__":
    counts = count(Path(sys.argv[1]))
    if len(sys.argv) == 3:
        weighted(counts, Path(sys.argv[2]))
