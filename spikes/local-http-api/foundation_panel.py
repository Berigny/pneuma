"""Replay hash-checked rare questions through the application's candidate selector.

Run with python -I foundation_panel.py <original run directory>. The test reader
receives only ordered synthetic text and opaque row labels. Scores concern
source location, never authorisation, factual support or generated answers.
"""
import json
import os
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parent / "assistant-eval"))
from rare_audit import RUNS, index, read, report, require  # noqa: E402


def script(directory, output):
    expected = {}

    def emit(*event):
        print(json.dumps(event), file=output)

    for tag in RUNS:
        _, person = read(directory / f"plain-{tag}.jsonl", "pneuma-assistant-eval-person/0")
        _, run = read(directory / f"trial-{tag}.jsonl", "pneuma-assistant-eval-run/0")
        keys = index(person, "key", "probe")
        facts = index(person, "fact", "id")
        cuts = index(run, "trace", "probe", "vault")
        emit("start", tag, "")
        # Strictly earlier turns only. Break same-time ties with probes first.
        events = (r for r in person if r["t"] in ("probe", "turn"))
        for row in sorted(events, key=lambda r: (r["at"], r["t"])):
            pid = row["id"]
            if row["t"] == "turn":
                for field in ("text", "reply"):
                    emit(field, pid, row[field])
            elif row["kind"] == "rare" and keys[pid]["must"]:
                fid, = keys[pid]["must"]
                if row["period"] - facts[fid]["from"] >= 23:
                    source, = cuts[pid]["must"][0]["records"]
                    label = f"{tag}/{pid}"
                    emit("probe", label, row["text"])
                    expected[label] = source["turn"], source["state"]
    require(len(expected) == 200, "wrong panel")
    return expected


def main(directory):
    report(directory)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "events.jsonl"
        with path.open("w", encoding="utf-8") as output:
            expected = script(directory, output)
        run = subprocess.run(
            ["cargo", "test", "--locked", "--release", "--offline", "--features", "trial-read",
             "--lib", "foundation::probes", "--", "--ignored", "--nocapture", "--test-threads=1"],
            cwd=ROOT, env=dict(os.environ, PNEUMA_SYNTHETIC_PANEL=str(path)),
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
        if run.returncode:
            raise RuntimeError(run.stdout[-2400:])
    seen = set()
    scores = Counter()
    for line in run.stdout.splitlines():
        if "projection rows=" in line:
            print(line[line.index("projection rows="):])
        if "selection [" in line:
            label, rows, rare, overlap = json.loads(line.split("selection ", 1)[1])
            require(label not in seen and len(rows) <= 6, "invalid selection")
            require(overlap == rows, "unattested overlap changed ordered candidates")
            scores["no_focus", "identical_six"] += 1
            seen.add(label)
            target, state = expected[label]
            scores[state, "probes"] += 1
            scores[state, "first"] += target in rows[:1]
            scores[state, "six"] += target in rows
            scores[state, "weighted_first"] += target in rare[:1]
            scores[state, "weighted_six"] += target in rare
            scores[state, "lost"] += target in rows and target not in rare
    require(seen == set(expected), "missing results")
    print(sorted(scores.items()))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
