"""Property request checks with misleading parent records and repeat names."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from test_task_paths import TREE, ROWS, TASKS, Snapshot, QUERY, PAIR
finally:
    sys.path.pop(0)


class Requests(unittest.TestCase):
    def test_property_cannot_be_replaced_by_a_shared_noun(self):
        rows = [dict(subject="joint", attribute="pin count", source="form", state="live")]
        cut = Snapshot(TREE, TASKS, rows)
        self.assertFalse(cut.read("For renewal, what colour is the hinge?", "anchored").selected)
        count = "For renewal, how many pins does the hinge carry?"
        # A full competing name can leave the reference unresolved.
        self.assertFalse(cut.read(count, "anchored").selected)
        self.assertEqual((0,), cut.read("For renewal, how many on the hinge?", "anchored").selected)

    def test_two_properties_require_their_own_subjects(self):
        cut = Snapshot(TREE, TASKS, ROWS)
        self.assertEqual((1,), cut.read(QUERY, "anchored").selected)
        self.assertEqual((1, 3), cut.read(PAIR, "anchored").selected)
        self.assertFalse(cut.read(PAIR.replace("colour", "height"), "anchored").selected)
        self.assertFalse(cut.read(PAIR, "anchored", blocked=["card"]).selected)
        self.assertFalse(cut.read(PAIR, "anchored", blocked=["one"]).selected)
        self.assertFalse(cut.read(QUERY.replace("renewal", "survey"), "anchored").selected)
