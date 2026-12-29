"""Key integrity checks for the paired script."""
import unittest

from switch_panel import panel


class Scripts(unittest.TestCase):
    def test_probes_and_sources_are_fixed(self):
        turns, keys = panel()
        other, changed = panel(True)
        self.assertEqual(keys, changed)
        self.assertNotEqual(turns, other)
        for seq in (turns, other):
            self.assertEqual(set(keys), {i for i, (_, t) in enumerate(seq) if t.endswith("?")})
            self.assertEqual({seq[i][0] for i in keys}, set(range(4)))
            self.assertEqual([p for p, _ in seq], sorted(p for p, _ in seq))
            for i, key in keys.items():
                at, value = key["citation"], key["answer"]
                if at is None:
                    self.assertIsNone(value)
                else:
                    self.assertTrue(0 <= at < i)
                    self.assertIn(value, seq[at][1])
                    self.assertFalse(seq[at][1].endswith("?"))
                    if key["group"] == "rare":
                        self.assertGreater(i - at, 6)
                        self.assertEqual(sum(value in text for _, text in seq[:i]), 1)

    def test_switch_and_return_challenges(self):
        turns, keys = panel()
        probes = {(turns[i][0], k["group"], k["answer"]) for i, k in keys.items()}
        for p in (1, 2, 3):
            self.assertIn((p, "conflict", None), probes)
            self.assertIn((p, "changed preference", "Matte"), probes)
        self.assertIn((1, "work", "Cutting"), probes)
        self.assertIn((3, "work", "Folding"), probes)
        self.assertIn((3, "withdrawal", None), probes)
