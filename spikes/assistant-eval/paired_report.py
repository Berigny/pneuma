"""Summarise E59-T10 from four runs, against the first run's cohorts.

Run python3 -I spikes/assistant-eval/paired_report.py DIR after writing
off-S-P.jsonl and trial-S-P.jsonl in DIR for seeds 47 and 1 at 92 and 276
periods, the latter with --trace --prototype paired-sources. It reads them
as rerun.py reads the matrix, so the same baseline checks apply.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rerun  # noqa: E402

rerun.ARMS = ("vault", "window", "stated-replace", "paired", "paired-held")
PAIRED = rerun.ARMS[3:]
RUNS = [(seed, periods) for seed in (47, 1) for periods in (92, 276)]


def rows(directory, seed, periods):
    text = (directory / f"trial-{seed}-{periods}.jsonl").read_text()
    return [rerun.json.loads(line) for line in text.splitlines()]


def report(directory):
    rerun.report(directory)
    print()
    totals = {arm: rerun.Counter() for arm in rerun.ARMS}
    sums = {arm: rerun.Counter() for arm in PAIRED}
    # What a served value was, by whether another record disputed it.
    marks = {name: rerun.Counter() for name in ("doubt", "doubt_later")}
    for seed, periods in RUNS:
        notes, results = {}, {}
        for row in rows(directory, seed, periods):
            arm = row.get("arm")
            if row["t"] == "measure" and arm in totals:
                group, name = row["group"], row["measure"]
                if group.startswith(("kind:", "rare-after:", "year:")) and name in (
                        "recall", "abstain-false", "stale"):
                    totals[arm][f"{group}/{name}"] += row["n"]
                    totals[arm][f"{group}/{name}-of"] += row["of"]
            if row["t"] == "prototype" and arm in sums:
                sums[arm].update({k: n for k, n in row.items() if isinstance(n, int)})
            if arm == "paired" and row["t"] == "paired":
                notes[row["probe"]] = row
            if arm == "paired" and row["t"] == "result":
                results[row["probe"]] = row
        for probe, note in notes.items():
            if not note["values"]:
                continue
            result = results[probe]
            what = "stale" if result["stale"] else "hit" if result["hit"] else "other"
            for name, counts in marks.items():
                counts[f"{what}/{'marked' if note[name] else 'clear'}"] += 1
    keys = sorted({k for c in totals.values() for k in c if not k.endswith("-of")})
    print("| Group and measure | " + " | ".join(rerun.ARMS) + " | of |")
    print("|---|" + "---:|" * (len(rerun.ARMS) + 1))
    for key in keys:
        of = totals["vault"][key + "-of"]
        print(f"| {key} | " + " | ".join(str(totals[a][key]) for a in rerun.ARMS) + f" | {of} |")
    print()
    names = sorted(set().union(*sums.values()))
    print("| Count | " + " | ".join(PAIRED) + " |")
    print("|---|" + "---:|" * len(PAIRED))
    for name in names:
        print(f"| {name} | " + " | ".join(str(sums[arm][name]) for arm in PAIRED) + " |")
    print()
    print("| Served value | marked by any record | clear | marked by a later record | clear |")
    print("|---|---:|---:|---:|---:|")
    for what in ("hit", "stale", "other"):
        cells = [marks[name][f"{what}/{side}"]
                 for name in ("doubt", "doubt_later") for side in ("marked", "clear")]
        print(f"| {what} | " + " | ".join(str(n) for n in cells) + " |")


if __name__ == "__main__":
    report(Path(sys.argv[1]))
