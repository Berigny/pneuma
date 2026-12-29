import unittest

from order_trial import order, requests
from source_choice import score


class Orders(unittest.TestCase):
    def test_permutation_is_independent_of_target(self):
        lines = ["My icon fill for Coral in Lake is Solid.",
                 "My icon fill for Gold in Lake is Striped.",
                 "My icon fill for Coral in Lake changed from Solid to Dotted.",
                 "I withdraw my icon fill for Coral in Lake."]
        orders = set()
        for seed in range(20):
            ids = order(lines, seed, 3)
            self.assertEqual(sorted(ids), list(range(4)))
            self.assertEqual([i for i in ids if i != 1], [0, 2, 3])
            orders.add(tuple(ids))
        self.assertGreater(len(orders), 1)
        self.assertEqual(order(lines + ["Unknown."], 3, 2), list(range(5)))

    def test_frozen_inputs_and_separate_keys(self):
        rows = list(requests())
        self.assertEqual(len(rows), 128)
        for row in rows:
            self.assertEqual(set(row), {"frame", "index", "indices", "split", "seed"})
            self.assertEqual(set(row["frame"]), {"system", "user"})
            self.assertEqual(sorted(row["indices"]), list(range(len(row["indices"]))))

    def test_remap_both_choices(self):
        task = dict(lines=["My slide direction for Iris in Lake is East.",
                           "My slide direction for Iris in Wood is West."],
                    question="Which way does Iris slide in Lake?", target=1,
                    domain="motion", job="retrieval")
        row = dict(indices=[1, 0], split="evaluation", seed=13, index=1)
        result = score(task, row, "2")
        self.assertEqual(result["picked"], 1)
        self.assertEqual(result["source"], 1)
        self.assertTrue(result["exact"] and result["correct"])
