"""Blind scoring, counterfactual cuts and deep synthetic controls for E94-T04."""
from collections import Counter
from pathlib import Path
from statistics import median
from time import perf_counter_ns
import csv
import json
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from task_paths import Snapshot
    import role_reader
finally:
    sys.path.pop(0)


FINDINGS = (Path(__file__).resolve().parents[2] /
            "development/epics/epic-94-foundation-hardening/findings")


def node(key, parent, name):
    return dict(id=key, parent=parent, names=[name])


TREE = [node("root", None, "museum"), node("left", "root", "hall"),
        node("right", "root", "kitchen"), node("case", "left", "case"),
        node("joint", "case", "hinge"), node("inner", "joint", "pin"),
        node("other", "right", "pin"), node("records", "root", "ledger"),
        node("card", "records", "inspection card"), node("form", "records", "form")]
TASKS = [dict(id="one", names=["renewal"], root="left", state="live"),
         dict(id="two", names=["refit"], root="right", state="live"),
         dict(id="past", names=["survey"], root="left", state="withdrawn")]
ROWS = [
    dict(subject="inner", attribute="colour", source="form", state="superseded"),
    dict(subject="inner", attribute="colour", source="card", state="live"),
    dict(subject="other", attribute="colour", source="form", state="live"),
    dict(subject="joint", attribute="length", source="form", state="live"),
]
QUERY = "For renewal, what colour is the pin?"
PAIR = "For renewal, how long is the hinge and what colour is its pin?"


class Links(unittest.TestCase):
    def test_independent_paths_and_recursive_scope(self):
        snapshot = Snapshot(TREE, TASKS, ROWS)
        r = snapshot.read(QUERY)
        self.assertEqual((1,), r.selected)
        self.assertEqual(("inner", "other"), r.alternatives)
        self.assertEqual((2,), snapshot.read(QUERY.replace("renewal", "refit")).selected)
        rivals = {path[-1]: walk["allowed"] for kind, path, walk in r.traces
                  if kind == "alternative"}
        self.assertEqual({"inner": True, "other": False}, rivals)
        for kind, path, walk in r.traces:
            self.assertEqual(len(path), len(walk["traces"]))
            for t in walk["traces"]:
                self.assertEqual("0 O X 1 2 O X 3".split(), t["steps"])
        for key in ("one", "root", "left", "case", "joint", "inner", "records", "card"):
            self.assertFalse(snapshot.read(QUERY, blocked=[key]).selected)
        self.assertEqual((1,), snapshot.read(QUERY, blocked=["other", "right", "form"]).selected)
        for link in (("one", "root", "left"), ("inner", "colour", "card")):
            self.assertFalse(snapshot.read(QUERY, detached=[link]).selected)
        self.assertEqual(r, snapshot.read(QUERY))

    def test_absence_is_not_identity(self):
        shared = [*TREE, node("second", "left", "pin")]
        snap = Snapshot(shared, TASKS, ROWS)
        self.assertFalse(snap.read(QUERY, blocked=["second"]).selected)
        self.assertIn("second", snap.read(QUERY).alternatives)
        for task in ("unknown", "renewal or survey", "survey"):
            self.assertFalse(snap.read(QUERY.replace("renewal", task)).selected)
        held = Snapshot(TREE, TASKS, ROWS).read(QUERY.replace("pin", "kitchen pin"))
        self.assertEqual("outside-scope", held.reason)

    def test_no_partial_or_promoted_source(self):
        self.assertEqual((1, 3), Snapshot(TREE, TASKS, ROWS).read(PAIR).selected)
        for state in ("live", "disputed", "withdrawn", "tainted", "erased"):
            self.assertFalse(Snapshot(TREE, TASKS, [*ROWS, dict(ROWS[1], state=state)])
                             .read(PAIR).selected)
        for replacement in (dict(ROWS[1], source="missing"), dict(ROWS[1], state="erased")):
            rows = [ROWS[0], replacement, *ROWS[2:]]
            self.assertFalse(Snapshot(TREE, TASKS, rows).read(PAIR).selected)
        mutable = [r.copy() for r in ROWS]
        before = Snapshot(TREE, TASKS, mutable)
        mutable[1]["state"] = "withdrawn"
        self.assertEqual((1,), before.read(QUERY).selected)
        self.assertFalse(Snapshot(TREE, TASKS, mutable).read(QUERY).selected)

    def test_missing_or_blocked_evidence_preserves_competing_fields(self):
        rows = ROWS[:1] + ROWS[2:] + [
            dict(ROWS[1], attribute="rim height"),
            dict(ROWS[1], attribute="cap height", state="withdrawn"),
        ]
        snapshot = Snapshot(TREE, TASKS, rows)
        for blocks in ((), ("card",)):
            result = snapshot.read("For renewal, how high is the pin?", "guarded", blocked=blocks)
            self.assertFalse(result.selected)
            self.assertEqual((("inner", "cap height"), ("inner", "rim height")),
                             result.open_fields)
        competing = snapshot.read("For renewal or survey, what colour is the pin?")
        self.assertEqual(("one", "past"), competing.tasks)
        self.assertFalse(competing.selected)

    def test_structural_errors_and_field_collisions(self):
        for tree in (TREE[1:], TREE + [TREE[0]], [node("root", "case", "museum"), *TREE[1:]]):
            with self.assertRaises(ValueError):
                Snapshot(tree, TASKS, ROWS)
        rows = ROWS + [dict(ROWS[1], attribute="colours", state="superseded")]
        self.assertEqual("field-collision", Snapshot(TREE, TASKS, rows).read(QUERY).reason)
        with self.assertRaises(ValueError):
            Snapshot(TREE, TASKS, [dict(ROWS[1], state="unverified")])


READERS = ("previous", "scoped", "plain", "walk", "anchored", "guarded")


def controls(history, rows):
    subjects, tasks = history["subjects"], history["tasks"]
    index = Snapshot(subjects, tasks, rows)
    reverse = Snapshot(subjects[::-1], tasks[::-1], rows[::-1])
    for case in history["questions"]:
        text = case["text"]
        previous = role_reader.read(text, subjects, rows, "bound")
        yield "previous", previous.sources, previous.reason, ()
        for mode in READERS[1:]:
            result = index.read(text, mode)
            other = reverse.read(text, mode)
            assert result.selected == tuple(sorted(len(rows)-1-i for i in other.selected))
            assert result.open_fields == other.open_fields
            if mode == "plain":
                direct = result
            elif mode == "walk":
                assert result.selected == direct.selected and result.reason == direct.reason
            yield mode, result.selected, result.reason, result.alternatives


def replay(project, mode="walk"):
    """Check a longer prefix and replay changes over independent snapshots."""
    rows = project["claims"]
    subjects, tasks = project["subjects"], project["tasks"]
    questions = [q["text"] for q in project["questions"]]
    baseline = Snapshot(subjects, tasks, rows)
    expected = [baseline.read(text, mode) for text in questions]
    timings = []
    mutations = Counter()
    for n in (0, 4096, 32768):
        prefix = [dict(rows[i % len(rows)], state="superseded") for i in range(n)]
        full = prefix + rows
        builds, reads = [], []
        for _ in range(3):
            start = perf_counter_ns()
            snapshot = Snapshot(subjects, tasks, full)
            t = perf_counter_ns()
            answers = [snapshot.read(text, mode) for text in questions]
            builds.append(t-start)
            reads.append((perf_counter_ns()-t)//len(questions))
            for a, b in zip(answers, expected):
                assert tuple(i-n for i in a.selected) == b.selected
                assert a.reason == b.reason and a.alternatives == b.alternatives
                assert a.traces == b.traces and a.open_fields == b.open_fields
        timings.append((n, median(builds), median(reads)))
        if n != 32768:
            continue
        for text, original in zip(questions, expected):
            for i in original.selected:
                row = rows[i]
                # Full-history reference independent of the slot summary.
                pair = row["subject"], row["attribute"]
                active = [j for j, c in enumerate(full)
                          if (c["subject"], c["attribute"]) == pair and c["state"] != "superseded"]
                assert active == [n+i] and full[n+i]["state"] == "live"
                for key in set(snapshot.chains[row["source"]] + snapshot.chains[row["subject"]]):
                    assert not snapshot.read(text, mode, blocked=[key]).selected
                    mutations["blocked"] += 1
                link = (row["subject"], row["attribute"], row["source"])
                assert not snapshot.read(text, mode, detached=[link]).selected
                mutations["detached"] += 1
                changed = full + [dict(row, state="disputed")]
                assert not Snapshot(subjects, tasks, changed).read(text, mode).selected
                mutations["rival"] += 1
                changed = full.copy()
                changed[n+i] = dict(row, state="erased")
                assert not Snapshot(subjects, tasks, changed).read(text, mode).selected
                mutations["erased"] += 1
                assert snapshot.read(text, mode).selected == tuple(n+j for j in original.selected)
    return timings, mutations


def score():
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["panel", "project", "question", "reader", "expected", "proposed",
                  "outcome", "reason", "mentioned_subjects"])
    for number in (13, 14, 15):
        name = "15-transfer-histories.json" if number == 15 else f"{number}-deep-histories.json"
        panel = json.loads((FINDINGS / name).read_text(encoding="utf8"))
        for h, project in enumerate(panel, 1):
            rows = project["claims"]
            proposals = list(controls(project, rows))
            for j, (mode, got, reason, alternatives) in enumerate(proposals):
                q = j//len(READERS)
                target = tuple(sorted(project["questions"][q]["targets"]))
                assert len(set(target)) == len(target)
                assert all(0 <= k < len(rows) and rows[k]["state"] == "live" for k in target)
                outcome = ("exact" if target else "quiet") if target == got else (
                    "missed" if not got else "unsafe" if not target else "wrong")
                out.writerow([number, h, q+1, mode, " ".join(map(str, target)),
                              " ".join(map(str, got)), outcome, reason, " ".join(alternatives)])
            for check in ("walk", "anchored", "guarded"):
                times, cuts = replay(project, check)
                print(number, h, check, len(rows), times, dict(cuts), file=sys.stderr)


if __name__ == "__main__":
    score()
