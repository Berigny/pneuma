"""Post-score diagnostics. Never send a key or a timing result back to a reader."""
from collections import Counter, defaultdict
import math
from pathlib import Path
from statistics import median
import sys
from time import perf_counter_ns

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import chat_decision
import checked_read
import intent
import interpret
import phrasing
import provider_trial
import relevance
from scoped import Trial


def grouped(records):
    """Simple alternative when all three structural coordinates are known."""
    by_key = defaultdict(list)
    for pos, (keys, _, _) in enumerate(records):
        by_key[keys[:3]].append(pos)
    return by_key


def exact(records, key, groups):
    found = tuple(groups.get(key, ()))
    return (found, tuple(i for i in found if records[i][0][3] in ("assert", "confirm", "correct")),
            tuple(i for i in found if records[i][0][3] in ("deny", "doubt", "correct")))


def scaling(size, repeats=11):
    # Distinct names, four fields and two contexts with a challenge every eighth row.
    # Rows are already parsed at this boundary. No claim about total retrieval latency.
    records = []
    for i in range(size):
        kind = ("deny", "correct", "doubt", "confirm")[i // 8 % 4] if i % 8 == 0 else "assert"
        keys = (("sample", str(i // 8)), ("length", "depth", "width", "colour")[i % 4],
                ("north" if i % 8 < 4 else "south",), kind)
        records.append((keys, str(i), None))
    queries = [records[(j * 29) % size][0][:3] for j in range(64)]
    times = {k: [] for k in ("build", "scan", "indexed", "groupBuild", "grouped")}
    for n in range(repeats):
        start = perf_counter_ns()
        directory = interpret.posting_lists(records)
        times["build"].append(perf_counter_ns() - start)
        start = perf_counter_ns()
        groups = grouped(records)
        times["groupBuild"].append(perf_counter_ns() - start)
        answers = {}
        order = ("scan", "indexed", "grouped")
        for arm in order[n % 3:] + order[:n % 3]:
            index = directory if arm == "indexed" else None
            start = perf_counter_ns()
            if arm == "grouped":
                values = [exact(records, key, groups) for key in queries]
            else:
                values = [interpret.lookup(records, key, index) for key in queries]
            times[arm].append((perf_counter_ns() - start) / len(queries))
            answers[arm] = values
        if not answers["scan"] == answers["indexed"] == answers["grouped"]:
            raise ValueError("lookup disagreement")
    cost = {k: median(v) for k, v in times.items()}
    saving = cost["scan"] - cost["indexed"]
    return dict(records=size, queries=len(queries), samples=times, medianNs=cost,
                breakEven=math.ceil(cost["build"] / saving) if saving > 0 else None)


def diagnose(records, report):
    results = []
    for probe in report["probes"]:
        pos = probe["position"]
        row, key = records[pos], probe["key"]
        current = row["prompt"]
        run = row["probe"]
        if key["answer"] is None:
            continue
        original = records[key["citation"]]
        source = original["result"]["record"]["prompt_id"]
        parsed = phrasing.read(original["prompt"])
        available = run["comparison"]["readings"]
        statement_holds = []
        reason = "unrecognised question"
        if available:
            reason = "unresolved reading"
        if len(available) == 1 and available[0]["usable"]:
            query = available[0]["question"]
            rows = chat_decision.proposals([r["prompt"] for r in records[:pos]], pos)
            kept = checked_read.exhaustive(query, intent.prepare(rows)[0])
            result = chat_decision.decide(query, kept, [t["id"] for t in kept],
                                          indexed=False, trial=Trial.COMBINED)
            reason = result["reason"]
            screened = chat_decision.scoped.screened(query, kept, Trial.COMBINED)
            statement_holds = [r["id"] for r in screened if not r["text"].endswith("?")
                               and not phrasing.read(r["text"])
                               and relevance.classify(query, r["text"]) == "hold"]
            if run["assertion"]:
                reason = "released"
        results.append(dict(position=pos, question=current, group=key["group"], reason=reason,
                            unparsedStatementHolds=statement_holds,
                            sourceRecognised=parsed is not None, ordinaryHit=source in run["hits"],
                            distance=pos-key["citation"]-1))
    return results


def measure(folder):
    output = {}
    for name in ("first", "second"):
        path = folder / name
        records = sum((provider_trial.load(path / f"stage-{n}.json") for n in range(2)), [])
        results = diagnose(records, provider_trial.load(path / "score.json"))
        output[name] = results
        print(name, Counter(t["reason"] for t in results))
    output["scaling"] = [scaling(n) for n in (16, 96, 512, 2048)]
    provider_trial.save(folder / "diagnostics.json", output)
    for row in output["scaling"]:
        print(row["records"], row["medianNs"], row["breakEven"])


if __name__ == "__main__":
    measure(Path(sys.argv[1]))
