"""Source selection over independent synthetic panels. No value generation."""
from collections import Counter
import csv
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from test_task_paths import Snapshot, TREE, TASKS, ROWS, QUERY, PAIR, FINDINGS, node
    from request_units import Quantity, equivalent
finally:
    sys.path.pop(0)


class Parts(unittest.TestCase):
    def test_parent_and_child_require_distinct_evidence(self):
        cut = Snapshot(TREE, TASKS, ROWS)
        for mode in ("parts", "compatible"):
            self.assertEqual((1, 3), cut.read(PAIR, mode).selected)
            self.assertFalse(cut.read(PAIR, mode, blocked=["form"]).selected)
            self.assertFalse(cut.read(PAIR, mode, detached=[("inner", "colour", "card")]).selected)
            self.assertEqual((1,), cut.read(QUERY, mode).selected)
            self.assertFalse(cut.read(QUERY.replace("renewal", "survey"), mode).selected)
            self.assertFalse(cut.read(QUERY.replace("renewal", "renewal or refit"), mode).selected)

    def test_homonymous_parts_need_a_witness(self):
        tree = TREE + [node("door", "left", "door"), node("rival", "door", "pin")]
        extra = dict(ROWS[1], subject="rival", state="disputed")
        cut = Snapshot(tree, TASKS, [*ROWS, extra])
        held = cut.read(QUERY, "compatible")
        self.assertFalse(held.selected)
        self.assertTrue({"inner", "rival"}.issubset(held.alternatives))
        self.assertFalse(cut.read(QUERY.replace("pin", "door pin"), "compatible").selected)
        answer = cut.read(QUERY.replace("pin", "hinge pin"), "compatible")
        self.assertEqual((1,), answer.selected)
        self.assertFalse(cut.read(QUERY.replace("pin", "kitchen pin"), "compatible").selected)

    def test_one_compatible_unit_does_not_bind_a_second_part(self):
        rows = [dict(ROWS[1], attribute="thickness"), dict(ROWS[3], attribute="length")]
        cut = Snapshot(TREE, TASKS, rows)
        q = "For renewal, what is the pin thickness in mm and what is the hinge length in cm?"
        self.assertEqual((0, 1), cut.read(q, "compatible").selected)
        for wrong in (q.replace("cm", "kg"), q.replace("mm", "litres"),
                      q.replace("length", "width"), q.replace("thickness", "depth"),
                      q.replace("mm", "inches")):
            self.assertFalse(cut.read(wrong, "compatible").selected)

    def test_an_adjective_in_the_name_is_not_a_request(self):
        tree = [*TREE, node("dial", "left", "wide dial")]
        rows = [dict(subject="dial", attribute="opening width", state="live", source="card")]
        cut = Snapshot(tree, TASKS, rows)
        for absent in ("thread pitch", "finish", "material", "count"):
            text = f"For renewal, what is the {absent} of the wide dial?"
            self.assertFalse(cut.read(text, "separate").selected)
        text = "For renewal, how wide is the opening of the wide dial?"
        self.assertEqual((0,), cut.read(text, "separate").selected)

    def test_second_clause_can_return_to_an_explicit_parent(self):
        rows = [dict(ROWS[1], attribute="diameter"), dict(ROWS[3], attribute="angle")]
        cut = Snapshot(TREE, TASKS, rows)
        q = "For renewal, what diameter is the pin on the hinge and what angle is that hinge at?"
        self.assertEqual((0, 1), cut.read(q, "separate").selected)
        self.assertFalse(cut.read(q.replace("diameter", "length"), "separate").selected)
        self.assertFalse(cut.read(q, "separate", blocked=["joint"]).selected)

    def test_dimension_in_the_name_of_an_instrument(self):
        tree = [*TREE, node("probe", "left", "height gauge")]
        rows = [dict(ROWS[1], subject="probe", attribute="height")]
        cut = Snapshot(tree, TASKS, rows)
        self.assertFalse(cut.read("For renewal, what finish is on the height gauge?", "paired").selected)
        height = "For renewal, what height was recorded on the height gauge?"
        self.assertEqual((0,), cut.read(height, "paired").selected)

    def test_both_containers_need_the_same_component(self):
        tree = TREE + [node("a", "left", "upper desk"), node("b", "left", "lower desk"),
                       node("x", "a", "desk knob"), node("y", "b", "desk knob")]
        rows = [dict(ROWS[1], subject=key, attribute="width") for key in ("a", "b", "x", "y")]
        ask = "For renewal, what are the widths of the knobs on the upper desk and lower desk?"
        self.assertEqual((2, 3), Snapshot(tree, TASKS, rows).read(ask, "paired").selected)
        for state in ("disputed", "erased", "withdrawn"):
            changed = rows[:3] + [dict(rows[3], state=state)]
            self.assertFalse(Snapshot(tree, TASKS, changed).read(ask, "paired").selected)
        missing = Snapshot(tree[:-1], TASKS, rows[:3])
        self.assertFalse(missing.read(ask, "paired").selected)
        ambiguous = Snapshot(tree + [node("z", "b", "rear knob")], TASKS, rows)
        self.assertFalse(ambiguous.read(ask, "paired").selected)
        self.assertFalse(Snapshot(tree, TASKS, rows).read(ask, "paired", blocked=["b"]).selected)

    def test_measurement_substitutions(self):
        # Isolate unit and property roles. All cases share the same
        # admitted object and source. Quantity text never supplies a link.
        families = {
            "linear": (("width", "height", "length", "depth", "diameter", "thickness"),
                       ("mm", "cm", "metres")),
            "mass": (("weight", "mass"), ("grams", "kg", "mg")),
            "volume": (("volume", "capacity"), ("mL", "litres", "ml")),
            "time": (("duration", "interval"), ("seconds", "minutes", "hours")),
        }
        totals = Counter()
        for group, (properties, units) in families.items():
            for prop in properties:
                cut = Snapshot(TREE, TASKS, [dict(ROWS[1], attribute="rim " + prop)])
                for changed, (_, alternatives) in families.items():
                    for unit in alternatives:
                        q = f"For renewal, what is the rim {prop} of the hinge pin in {unit}?"
                        picks = cut.read(q, "paired").selected
                        self.assertEqual((0,) if changed == group else (), picks, q)
                        totals["correct" if changed == group else "withheld"] += 1
                for other in properties:
                    if other == prop:
                        continue
                    q = f"For renewal, what is the rim {other} of the hinge pin in {units[0]}?"
                    self.assertFalse(cut.read(q, "paired").selected, q)
                    totals["different"] += 1
        self.assertEqual(Counter(correct=36, withheld=108, different=36), totals)

    def test_exact_values_keep_object_dimension_and_literal(self):
        for field, a, b in [("leaf width", "2 metres", "200 cm"),
                            ("mass", "2 kg", "2000 g"), ("volume", "1 L", "1000 ml"),
                            ("height", "4 cm", "40 mm")]:
            left = Quantity("one", field, a)
            right = Quantity("one", field, b)
            self.assertTrue(equivalent(left, right))
            self.assertEqual(left.literal, a)
            self.assertFalse(equivalent(left, Quantity("two", field, b)))
            self.assertFalse(equivalent(left, Quantity("one", "length", b)))
        width = Quantity("one", "width", "1 m")
        for invalid in ("1 kg", "01 m", "about 1 metre", "99 cm", "1 m/s", "1 cm", "1"):
            self.assertFalse(equivalent(width, Quantity("one", "width", invalid)))
        self.assertFalse(equivalent(Quantity("one", "width", "1 kg"),
                                    Quantity("one", "width", "1 kg")))


PANELS = ("13-deep-histories", "14-deep-histories", "15-transfer-histories",
          "20-components", "21-measurements", "22-independent-parts")
MODES = ("guarded", "parts", "compatible", "separate", "paired")


def compare(project):
    subjects, tasks, rows = project["subjects"], project["tasks"], project["claims"]
    index = Snapshot(subjects, tasks, rows)
    reversed_index = Snapshot(subjects[::-1], tasks[::-1], rows[::-1])
    for j, case in enumerate(project["questions"], 1):
        for mode in MODES:
            result = index.read(case["text"], mode)
            reverse = reversed_index.read(case["text"], mode)
            assert result.selected == tuple(sorted(len(rows)-1-i for i in reverse.selected))
            assert result.reason == reverse.reason
            assert result.open_fields == reverse.open_fields
            if mode in ("compatible", "separate", "paired"):
                for i in result.selected:
                    row = rows[i]
                    subject, source = row["subject"], row["source"]
                    link = (subject, row["attribute"], source)
                    assert not index.read(case["text"], mode, detached=[link]).selected
                    assert not index.read(case["text"], mode, blocked=[source]).selected
                    stale = rows.copy()
                    stale[i] = dict(row, state="erased")
                    assert not Snapshot(subjects, tasks, stale).read(case["text"], mode).selected

            expected = tuple(sorted(case["targets"]))
            assert len(set(expected)) == len(expected)
            assert all(0 <= i < len(rows) and rows[i]["state"] == "live" for i in expected)
            actual = result.selected
            outcome = ("exact" if expected else "quiet") if actual == expected else (
                "missed" if not actual else "unsafe" if not expected else "wrong")
            yield j, mode, " ".join(map(str, expected)), " ".join(map(str, actual)), outcome, result.reason


def score():
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow("panel project question reader expected selected outcome reason".split())
    for name in PANELS:
        panel = json.loads((FINDINGS / f"{name}.json").read_text(encoding="utf8"))
        totals = Counter()
        for h, project in enumerate(panel, 1):
            for row in compare(project):
                output.writerow([name[:2], h, *row])
                totals[row[1], row[-2]] += 1
        print(name, dict(totals), file=sys.stderr)


if __name__ == "__main__":
    score()
