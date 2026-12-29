import itertools
import unittest

import goal_scores as scores


class Evidence(unittest.TestCase):
    def test_exact_all_bands_and_one_top(self):
        values = []
        for intact, linked, pair in itertools.product((0, 1, 3, 6), repeat=3):
            view = scores.evidence(dict(intact=intact, linked=linked,
                                        constraint=1 if pair else 0, adaptation=max(1, pair-1) if pair else 0))
            values.append(view["score"])
            self.assertEqual(view["counted"] == "durable", view["score"] == 336)
        self.assertEqual(values.count(336), 1)
        self.assertEqual(len(set(values)), 24)

    def test_growth_with_independent_items(self):
        for linked, constraint, adaptation, expected, gap in (
                (3, 0, 0, 0, 9), (3, 1, 1, 48, 7), (3, 1, 2, 120, 6), (6, 4, 5, 336, 0)):
            row = dict(intact=6, linked=linked, constraint=constraint, adaptation=adaptation)
            view = scores.evidence(row)
            self.assertEqual((view["score"], view["missing"]), (expected, gap))
            self.assertEqual(view["counts"], row)
        self.assertEqual(scores.evidence(dict(intact=6, linked=6, constraint=9, adaptation=0))["score"], 0)

    def test_unsupported_counts_are_never_filled(self):
        self.assertIsNone(scores.receipt(None))
        data = dict(intact="6", linked="6", constraint="6", adaptation="2",
                    score="336", grade="thin", state="Active")
        actual = scores.receipt(data)
        self.assertEqual(actual["reported"], "thin")
        self.assertEqual(actual["counted"], "durable")
        for change in (dict(score="504"), dict(linked="06"), dict(intact=True)):
            with self.assertRaises(ValueError):
                scores.receipt(dict(data, **change))
