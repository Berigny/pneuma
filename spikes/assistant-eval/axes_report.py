"""Compare the extra questions on the four readers. Takes a folder of paired runs."""
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

from rerun import FIRST, require
from order_report import rate, table


def digest(data):
    return hashlib.sha256(data).hexdigest()


def report(root):
    results = []
    totals = Counter()
    by_words = Counter()
    arms = ("vault", "window", "similar", "profile")
    for seed in (47, 1):
        for periods in (92, 276):
            tag = f"{seed}-{periods}"

            def data(label):
                return (root / f"{label}-{tag}.jsonl").read_bytes()
            plain, expanded = data("plain"), data("expanded")
            off, on = data("axesoff"), data("axes")
            marker = f"| seed {seed}, {periods} periods |"
            line, = (s for s in FIRST.read_text(encoding="utf8").splitlines() if s.startswith(marker))
            expected = re.findall(r"[a-f0-9]{64}", line)[0]
            require(digest(off) == expected, "control changed")
            require(digest(plain) == json.loads(off.splitlines()[0])["person"]["sha256"], "ordinary input")
            rows = [json.loads(s) for s in on.splitlines()]
            require(digest(expanded) == rows[0]["person"]["sha256"], "expanded input")
            print(f"- {tag} · `{digest(expanded)}` · `{digest(on)}`")
            questions = {r["id"] for r in map(json.loads, expanded.splitlines())
                         if r["t"] == "probe" and r["id"].startswith("xp")}
            require(len(questions) == 12 * ((periods + 7) // 8), "missing question")
            for arm in arms:
                scored = [r["probe"] for r in rows if r["t"] == "result"
                          and r["arm"] == arm and r["probe"].startswith("xp")]
                require(set(scored) == questions and len(scored) == len(questions), "unscored probe")
                scores = {(r["group"], r["measure"]): (r["n"], r["of"]) for r in rows
                          if r["t"] == "measure" and r["arm"] == arm}
                cells = [tag, arm]
                for kind in ("across", "past", "change"):
                    one = scores["kind:" + kind, "recall"]
                    cells.append(rate(*one))
                    for wording in ("direct", "paraphrase"):
                        hit, count = scores[f"axes:{kind}:{wording}", "recall"]
                        by_words[arm, kind, wording] += hit
                        by_words["n", arm, kind, wording] += count
                for measure in ("recall", "precise", "stale", "stale-only", "abstain-correct",
                                "abstain-false", "closed", "tainted"):
                    good, count = scores["axes", measure]
                    totals[arm, measure] += good
                    totals["n", arm, measure] += count
                    if measure in ("stale", "abstain-correct"):
                        cells.append(rate(good, count))
                results.append(cells)
    table(("Run", "Reader", "Across", "Past", "Change", "Stale", "Right silence"), results)
    names = ("recall", "precise", "stale", "stale-only", "abstain-correct", "abstain-false", "closed", "tainted")
    table(("Reader", *names), [[a] + [f"{totals[a,m]}/{totals['n',a,m]}" for m in names] for a in arms])
    table(("Reader", "Kind", "Direct", "Paraphrase"),
          [[a, k] + [f"{by_words[a,k,w]}/{by_words['n',a,k,w]}" for w in ("direct","paraphrase")]
           for a in arms for k in ("across", "past", "change")])


if __name__ == "__main__":
    report(Path(sys.argv[1]))
