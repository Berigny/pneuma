"""E60-T01. Score two withholding policies on paired synthetic harness outputs.

Usage: python3 -I spikes/assistant-eval/retrieval.py FOLDER SEED-PERIODS [...]
Each tag names plain, order (--word-order --trace), expanded and axes files.
No history, index or score in the input is changed by this diagnostic.
"""
import hashlib
import json
from collections import Counter, defaultdict
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from rerun import CAUSES, cohort, require
finally:
    sys.path.pop(0)


AGES = {"3m": 23, "12m": 92, "60m": 456}
QUESTIONS = (
    r"Where do (\w+) and (\w+) live now\?",
    r"Which towns are home to (\w+) and (\w+) today\?",
    r"Where did (\w+) live on day \d+\?",
    r"Which town was home to (\w+) on day \d+\?",
    r"Where did (\w+) live on day \d+ and where on day \d+\?",
    r"Which towns mark the move by (\w+) between day \d+ and day \d+\?",
)
RESIDENCE = re.compile(r"From day \d+, (\w+) lives in .+\.")


def covers_subjects(question, replies):
    """Only for the synthetic templates. No inference about whether a date is right."""
    for pattern in QUESTIONS:
        match = re.fullmatch(pattern, question)
        if match:
            seen = {m[1] for text in replies if (m := RESIDENCE.fullmatch(text))}
            return seen.issuperset(match.groups())
    raise ValueError("unexpected residence question")


def common_only(meta):
    return meta["union"] == 1 and 10 * meta["rarest"] > meta["docs"]


def index(rows, kind, key="probe", arm=None):
    found = {}
    for row in rows:
        if row["t"] == kind and (arm is None or row["arm"] == arm):
            require(row[key] not in found, f"duplicate {kind} {row[key]}")
            found[row[key]] = row
    return found


def at_cut(person, turns):
    """Capture only the response texts the arm returned before each question."""
    available = {}
    for r in person:
        if r["t"] == "turn":
            require(r["id"] not in available, "duplicate turn")
            available[r["id"]] = r["reply"]
        if r["t"] == "probe" and r["id"] in turns:
            ids = turns[r["id"]]
            require(all(t in available for t in ids), "unknown or future turn")
            yield r["id"], covers_subjects(r["text"], [available[t] for t in ids])


def pair(c, window, before, keep):
    """Score a fixed choice. Count only required answers as wins or losses."""
    after = keep and before["hit"]
    c["asked"] += bool(before["must"])
    c["controls"] += before["abstain"]
    c["window"] += window["hit"]
    c["before"] += before["hit"]
    c["after"] += after
    c["wins"] += after and not window["hit"]
    c["losses"] += window["hit"] and not after
    c["window_false"] += window["abstain"] and not window["empty"]
    false = before["abstain"] and not before["empty"]
    c["false"] += false
    c["prevented"] += false and not keep
    c["lost"] += before["hit"] and not keep
    c["still_false"] += false and keep
    c["wrong"] += bool(before["must"]) and not before["empty"] and not before["hit"] and keep
    c["stale"] += bool(before["stale"]) and keep


def check_arm(rows, arm, keys):
    values = index(rows, "result", arm=arm)
    require(values.keys() == keys.keys(), f"unpaired results for {arm}")
    for key, row in values.items():
        require(row["must"] == keys[key]["must"] and row["abstain"] == keys[key]["abstain"]
                and bool(row["must"]) != row["abstain"], "key mismatch")
        require(row["empty"] == (not row["turns"])
                and not (row["hit"] and (row["empty"] or row["abstain"])), "invalid result")
    return values


def ordinary(person, rows, keys, window, vault):
    probes = index(person, "probe", "id")
    facts = index(person, "fact", "id")
    traces = index(rows, "trace")
    detail = index(rows, "order")
    ordered = check_arm(rows, "word-order", keys)
    require(traces.keys() == detail.keys() == probes.keys(), "incomplete trace")
    totals = defaultdict(Counter)
    for key, probe in probes.items():
        trace = traces[key]
        base = vault[key]
        require([m["fact"] for m in trace["must"]] == base["must"], "wrong trace")
        cause = cohort(trace)
        require((cause == "hit") == base["hit"], "inconsistent trace")
        require(base["empty"] == ordered[key]["empty"], "ordering changed abstention")
        pair(totals["vault"], window[key], base, True)
        pair(totals["order"], window[key], ordered[key], not common_only(detail[key]))
        totals["causes"][cause] += 1
        if probe["kind"] != "rare" or not base["must"]:
            continue
        fact = facts[base["must"][0]]
        require(fact["kind"] == "rare" and fact["from"] is not None
                and fact["from"] <= probe["period"], "invalid rare origin")
        age = probe["period"] - fact["from"]
        for label, threshold in AGES.items():
            if age >= threshold:
                c = totals[label]
                pair(c, window[key], base, True)
                if not base["hit"]:
                    c[cause] += 1
    for label in AGES:
        c = totals[label]
        require(c["before"] + sum(c[k] for k in CAUSES) == c["asked"], "unassigned miss")
        for arm, field in (("window", "window"), ("vault", "before")):
            measure = [(r["n"], r["of"]) for r in rows if r["t"] == "measure" and
                       r["arm"] == arm and r["group"] == "rare-after:" + label
                       and r["measure"] == "recall"]
            require(measure == [(c[field], c["asked"])] or not measure and not c["asked"],
                    "age mismatch")
    return totals


def read(root, tag, extra):
    def raw(label):
        return (root / f"{label}-{tag}.jsonl").read_bytes()
    original, output = (raw("expanded"), raw("axes")) if extra else (raw("plain"), raw("order"))
    person = [json.loads(r) for r in original.splitlines()]
    rows = [json.loads(r) for r in output.splitlines()]
    header = person[0]
    require(f'{header["seed"]}-{header["periods"]}' == tag and
            bool(header.get("axes_probes")) == extra and
            rows[0]["person"]["sha256"] == hashlib.sha256(original).hexdigest(),
            "different person or parameters")
    keys = index(person, "key")
    require(index(person, "probe", "id").keys() == keys.keys() and keys, "unpaired probes")
    window = check_arm(rows, "window", keys)
    vault = check_arm(rows, "vault", keys)
    if not extra:
        return ordinary(person, rows, keys, window, vault)
    turns = {k: r["turns"] for k, r in vault.items() if k.startswith("xp")}
    expected = 12 * ((header["periods"] + header["probe_every"] - 1) // header["probe_every"])
    require(len(turns) == expected, "missing residence questions")
    counts = Counter()
    for key, keep in at_cut(person, turns):
        pair(counts, window[key], vault[key], keep)
    return {"subjects": counts}


def report(root, tags):
    require(tags and len(set(tags)) == len(tags) and
            all(re.fullmatch(r"[0-9]+-[0-9]+", tag) for tag in tags), "expected unique run tags")
    combined = defaultdict(Counter)
    for tag in tags:
        for extra in (False, True):
            for group, counts in read(root, tag, extra).items():
                combined[group].update(counts)
    print("Runs", *tags)
    print("Cause", *CAUSES)
    for group in ("causes", *AGES):
        c = combined[group]
        if group == "causes" or c["asked"]:
            print(group, *(c[k] for k in CAUSES))
        else:
            print(group, "unmeasured")
    fields = ("asked", "window", "before", "after", "wins", "losses", "lost", "controls",
              "window_false", "false", "prevented", "still_false", "wrong", "stale")
    print("Reader", *fields)
    for group in ("vault", "order", "subjects", *AGES):
        c = combined[group]
        if c["asked"] or c["controls"]:
            print(group, *(c[k] for k in fields))


if __name__ == "__main__":
    report(Path(sys.argv[1]), sys.argv[2:])
