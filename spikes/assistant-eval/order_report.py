"""Rebuild the tables for E59-T02, including all probes whose hit order changed."""
import hashlib
import json
import re
import sys
from collections import Counter
from functools import lru_cache
from pathlib import Path

# The sibling reader defines the six fixed cohorts from E47-T03.
from rerun import CAUSES, FIRST, cohort, require


@lru_cache(None)
def lower(s, n):
    """The harness's one-sided exact 95% bound, in hundredths of a percent."""
    if not s:
        return 0
    lo, hi = 0, 10000
    whole = hi ** n
    while lo < hi:
        j = (lo + hi + 1) // 2
        term = tail = j ** n
        for k in range(n, s, -1):
            term = term * k * (10000 - j) // ((n - k + 1) * j)
            tail += term
        if 20 * tail <= whole:
            lo = j
        else:
            hi = j - 1
    return lo


def rate(s, n):
    def pct(x):
        return f"{x // 100}.{x % 100:02}"
    return f"{s}/{n} ({pct(lower(s,n))}–{pct(10000-lower(n-s,n))})"


def read(directory, seed, periods):
    tag = f"{seed}-{periods}"
    raw = (directory / f"order-{tag}.jsonl").read_bytes()
    off = (directory / f"orderoff-{tag}.jsonl").read_bytes()
    marker = f"| seed {seed}, {periods} periods |"
    line, = (s for s in FIRST.read_text(encoding="utf8").splitlines() if s.startswith(marker))
    hashes = re.findall(r"[a-f0-9]{64}", line)
    parts = raw.splitlines(keepends=True)
    rows = [json.loads(s) for s in parts]
    start = next(i for i, row in enumerate(rows) if row["t"] == "prototype")
    require(raw.startswith(off) and hashlib.sha256(off).hexdigest() == hashes[0] and
            hashlib.sha256(b"".join(parts[:start])).hexdigest() == hashes[1], "baseline drift")
    print(f"- {tag} · `{hashlib.sha256(raw).hexdigest()}`")
    def probes(kind, arm=None):
        selected = [r for r in rows if r["t"] == kind and (arm is None or r["arm"] == arm)]
        result = {r["probe"]: r for r in selected}
        require(len(result) == len(selected), "duplicate probe")
        return result
    trace, details = probes("trace"), probes("order")
    base, ordered = probes("result", "vault"), probes("result", "word-order")
    require(trace.keys() == details.keys() == base.keys() == ordered.keys(), "missing probe")
    counts = Counter()
    changed = []
    examples = []
    for key, before in base.items():
        after, meta = ordered[key], details[key]
        group = cohort(trace[key])
        require(before["empty"] == after["empty"], "ordering changed abstention")
        require(after["items"] == min(meta["eligible"], 20), "lost a verified hit")
        if before["answer"] != after["answer"]:
            changed.append(key)
            counts["membership"] += set(before["turns"]) != set(after["turns"])
        if before["hit"] != after["hit"]:
            require(group == ("hit" if before["hit"] else "cut"), "unexpected gain or loss")
            outcome = "lost" if before["hit"] else "gained"
            counts[outcome] += 1
            examples.append((meta["docs"], meta["eligible"], seed, periods, key, outcome))
        for name, r in (("vault", before), ("word-order", after)):
            if r["must"] and not r["hit"]:
                counts[name, "cut" if group == "hit" else group] += 1
        if after["empty"]:
            continue
        common = 10 * meta["rarest"] > meta["docs"]
        for name, rule in (("one common word", common and meta["union"] == 1),
                           ("only common words", common),
                           ("no two terms together", meta["best"] < 2),
                           ("under half together", 2 * meta["best"] < meta["terms"])):
            if rule:
                counts[name, "false prevented"] += after["abstain"]
                counts[name, "hits lost"] += after["hit"]
    counts["changed"] = len(changed)
    measures = []
    causes = []
    for arm in ("vault", "word-order"):
        scores = {r["measure"]: r for r in rows if r["t"] == "measure" and
                  r["arm"] == arm and r["group"] == "all"}
        for m in scores.values():
            require(m["lo"] == lower(m["n"], m["of"]) and
                    m["hi"] == 10000 - lower(m["of"]-m["n"], m["of"]), "bound mismatch")
        cells = [tag, arm]
        for name in ("recall", "precise", "abstain-correct", "abstain-false"):
            cells.append(rate(scores[name]["n"], scores[name]["of"]))
        ac = scores["abstain-correct"]
        cells.append(rate(ac["of"]-ac["n"], ac["of"]))
        measures.append(cells)
        n = scores["recall"]["of"]
        require(sum(counts[arm, c] for c in CAUSES) + scores["recall"]["n"] == n, "missing cause")
        causes.append([tag, arm] + [rate(counts[arm,c], n) for c in CAUSES])
    return measures, causes, counts, examples, changed


def table(head, rows):
    print("\n| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for row in rows:
        print("| " + " | ".join(map(str, row)) + " |")


def main(directory):
    measures, misses, changes, examples, ids = [], [], [], [], []
    combined = Counter()
    for s in (47, 1):
        for p in (92, 276):
            a, b, counts, cases, changed = read(directory, s, p)
            measures.extend(a)
            misses.extend(b)
            changes.append([s, p] + [counts[k] for k in ("changed", "membership", "gained", "lost")])
            combined.update(counts)
            examples.extend(cases)
            ids.append(f"**{s}-{p}** " + ", ".join(changed))
    require([combined["vault", c] for c in CAUSES] == [190, 27, 192, 141, 52, 93], "cohort drift")
    table(("Run","Order","Recall","Precise","Right silence","Wrong silence","False answers"),measures)
    table(["Run", "Order", *CAUSES], misses)
    table(("Seed","Periods","Changed","Membership","Gained","Lost"),changes)
    table(("Hypothetical reason for silence","False answers prevented","Hits lost"),
          [[name,combined[name, "false prevented"], combined[name, "hits lost"]] for name in
           ("one common word","only common words","no two terms together","under half together")])
    for outcome in ("gained", "lost"):
        print(min((x for x in examples if x[-1] == outcome), default="none"))
    print("\n".join(ids))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
