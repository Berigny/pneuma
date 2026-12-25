"""Summarise E60-T08 from four runs, against the first run's cohorts.

Run python3 -I spikes/assistant-eval/stated_report.py DIR after writing
off-S-P.jsonl and trial-S-P.jsonl in DIR for seeds 47 and 1 at 92 and 276
periods, the latter with --trace --prototype stated-facts. It reads them as
rerun.py reads the matrix, so the same baseline checks apply.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rerun  # noqa: E402

rerun.ARMS = ("vault", "window", "stated", "stated-lasting", "stated-replace")


def report(directory):
    rerun.report(directory)
    print()
    totals = {arm: rerun.Counter() for arm in rerun.ARMS}
    for seed in (47, 1):
        for periods in (92, 276):
            rows = [rerun.json.loads(s) for s in
                    (directory / f"trial-{seed}-{periods}.jsonl").read_text().splitlines()]
            for row in rows:
                if row["t"] == "measure" and row.get("arm") in totals:
                    group, name = row["group"], row["measure"]
                    if group.startswith(("kind:", "rare-after:", "year:")) and name in (
                            "recall", "abstain-false", "stale"):
                        totals[row["arm"]][f"{group}/{name}"] += row["n"]
                        totals[row["arm"]][f"{group}/{name}-of"] += row["of"]
    keys = sorted({k for c in totals.values() for k in c if not k.endswith("-of")})
    print("| Group and measure | " + " | ".join(rerun.ARMS) + " | of |")
    print("|---|" + "---:|" * (len(rerun.ARMS) + 1))
    for key in keys:
        of = totals["vault"][key + "-of"]
        print(f"| {key} | " + " | ".join(str(totals[a][key]) for a in rerun.ARMS) + f" | {of} |")
    print()
    stated = rerun.ARMS[2:]
    sums = {arm: rerun.Counter() for arm in stated}
    for seed in (47, 1):
        for periods in (92, 276):
            for line in (directory / f"trial-{seed}-{periods}.jsonl").read_text().splitlines():
                row = rerun.json.loads(line)
                if row["t"] == "prototype" and row["arm"] in sums:
                    sums[row["arm"]].update({k: n for k, n in row.items() if isinstance(n, int)})
    names = ("turns_checked", "stating_turns", "sources", "placed", "served_facts",
             "silent", "silent_faded", "silent_undecided")
    print("| Arm | " + " | ".join(names) + " |")
    print("|---|" + "---:|" * len(names))
    for arm in stated:
        print(f"| {arm} | " + " | ".join(str(sums[arm][n]) for n in names) + " |")


if __name__ == "__main__":
    report(Path(sys.argv[1]))
