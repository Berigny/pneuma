"""Finite counterexamples for the owner-supplied growth and grouping ideas.

These calculations concern work scheduling only. They have no dependency
on the reference examples or on a production catalogue.
"""
from collections import Counter
from itertools import combinations, permutations, product
import unittest


def even_face_loads():
    # Enumerate coordinate pairs, then the four choices of fixed signs.
    pairs = tuple(combinations(range(4), 2))
    corners = [(), *pairs, tuple(range(4))]
    edges = {}
    for pair in pairs:
        fixed = sorted(set(range(4)) - set(pair))
        edges[pair] = [
            tuple(i for i, v in enumerate(corners)
                  if tuple(axis in v for axis in fixed) == bits)
            for bits in product((False, True), repeat=2)
        ]
    for order in permutations(pairs):
        loads = [0] * len(corners)
        for pair in order:
            for edge in edges[pair]:
                assert len(edge) == 2
                loads[min(edge, key=loads.__getitem__)] += 1
        yield tuple(sorted(loads))


def inspect(tree):
    if tree is None:
        return 5, True
    if len(tree) not in (2, 5):
        return 0, False
    children = [inspect(child) for child in tree]
    return (sum(n for n, _ in children),
            len({n for n, _ in children}) == 1 and all(ok for _, ok in children))


class Scheduling(unittest.TestCase):
    def test_uniform_steps_have_a_dimension_limit(self):
        for d, size, steps, remainder in [(3, 15, 3, 0), (4, 25, 7, 0), (5, 43, 12, 8)]:
            self.assertEqual(size, 1 + 2*d + 2**d)
            self.assertEqual((steps, remainder), divmod(3**d - size, 2**(d-1)))

    def test_greedy_choice_is_order_sensitive(self):
        self.assertEqual((3,)*8, next(even_face_loads()))
        self.assertEqual({(3,)*8: 276, (2, 2, 3, 3, 3, 3, 4, 4): 444},
                         Counter(even_face_loads()))

    def test_equal_populations_can_hide_an_unbalanced_child(self):
        tree = None
        for arity, expected in [(2, 10), (5, 50), (2, 100), (5, 500), (2, 1000), (2, 2000)]:
            tree = (tree,) * arity
            self.assertEqual((expected, True), inspect(tree))
        ten = (None, None)
        bad = (None, (None, ten))
        good = (ten, ten)
        self.assertEqual((20, False), inspect(bad))
        self.assertEqual((20, True), inspect(good))
        for pair in ((bad, good), (good, bad)):
            self.assertEqual((40, False), inspect(pair))
        self.assertFalse(inspect(())[1])
