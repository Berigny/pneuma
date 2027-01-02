"""Post-panel diagnostic. Hold mismatched measures and replay changing cuts."""
from collections import Counter
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from test_task_paths import FINDINGS, Snapshot, TREE, TASKS, ROWS, QUERY
    from property_requests import MEASURES, words
finally:
    sys.path.pop(0)


def substitutions(panel):
    """Use unique names and one explicit dimension, then replace just that
    dimension with each of the other dimensions absent on the subject."""
    stats = Counter()
    for project in panel:
        rows = project["claims"]
        index = Snapshot(project["subjects"], project["tasks"], rows)
        names = {s["id"]: s["names"][0] for s in project["subjects"]}
        for task in project["tasks"]:
            if task["state"] != "live":
                continue
            root = task["root"]
            for i, row in enumerate(rows):
                key = row["subject"]
                if root not in index.chains[key] or row["state"] != "live":
                    continue
                label = frozenset(words(names[key]))
                if sum(root in index.chains[k] and label in labels
                       for k, labels in index.labels.items()) != 1:
                    continue
                field = words(row["attribute"])
                measures = MEASURES.intersection(field)
                if len(measures) != 1:
                    continue
                phrase = f"For {task['names'][0]}, what is the {{}} of the {names[key]}?"
                correct = phrase.format(" ".join(field))
                stats["considered"] += 1
                if index.read(correct, "anchored").selected != (i,):
                    continue
                stats["original"] += 1
                assert index.read(correct, "guarded").selected == (i,)
                known = set().union(*(f for k, f in index.fields if k == key))
                for other in sorted(MEASURES - known):
                    changed = phrase.format(" ".join(other if w in measures else w for w in field))
                    stats["changed"] += 1
                    for mode in ("anchored", "guarded"):
                        if index.read(changed, mode).selected:
                            stats[mode] += 1
    return stats


class ChangingCuts(unittest.TestCase):
    def test_incompatible_measure(self):
        rows = [dict(subject="inner", attribute="rim length", source="form", state="live")]
        snap = Snapshot(TREE, TASKS, rows)
        query = "For renewal, what width was recorded on the pin rim?"
        self.assertEqual((0,), snap.read(query, "anchored").selected)
        self.assertFalse(snap.read(query, "guarded").selected)
        self.assertEqual((0,), snap.read(query.replace("width", "length"), "guarded").selected)

    def test_cut_specific_sources_over_an_expanding_catalogue(self):
        # Chronological snapshots, including unrelated live material and
        # corrections. State comes from the fixture at each cut.
        history = [r.copy() for r in ROWS]
        controls = [(Snapshot(TREE, TASKS, history), (1,))]
        for cycle in range(8):
            history.extend(dict(subject="other", attribute=f"channel {4096*cycle+j}",
                                source="form", state="live") for j in range(4096))
            previous = controls[-1][1][0]
            history[previous] = dict(history[previous], state="superseded")
            history.append(dict(ROWS[1], source="form" if cycle % 2 == 0 else "card"))
            live = len(history)-1
            snapshot = Snapshot(TREE, TASKS, history)
            controls.append((snapshot, (live,)))
            self.assertEqual((live,), snapshot.read(QUERY, "guarded").selected)
            self.assertFalse(snapshot.read(QUERY, "guarded", blocked=[history[live]["source"]]).selected)
            held = Snapshot(TREE, TASKS, history + [dict(ROWS[1], state="disputed")])
            self.assertFalse(held.read(QUERY, "guarded").selected)
        history[-1] = dict(history[-1], state="erased")
        self.assertFalse(Snapshot(TREE, TASKS, history).read(QUERY, "guarded").selected)
        for cut, expected in reversed(controls):
            self.assertEqual(expected, cut.read(QUERY, "guarded").selected)


if __name__ == "__main__":
    for name in ("13-deep-histories", "14-deep-histories", "15-transfer-histories"):
        panel = json.loads((FINDINGS / f"{name}.json").read_text(encoding="utf8"))
        counts = substitutions(panel)
        print(name, dict(counts))
        assert counts["changed"] and not counts["guarded"]
