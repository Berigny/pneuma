"""Synthetic checks for explicit live replacement and release."""

import unittest

from live_chain import select


class LiveChainTests(unittest.TestCase):
    def both_orders(self, rows, candidates, expected):
        for ordering in (rows, list(reversed(rows))):
            with self.subTest(rows=ordering, candidates=candidates):
                self.assertEqual(select(ordering, candidates), expected)

    def test_explicit_chain_releases_only_the_terminal_value_in_both_orders(self):
        rows = [
            ("a", "assert", "Teal", None),
            ("b", "correct", "Amber", "Teal"),
            ("c", "correct", "Lilac", "Amber"),
        ]
        self.both_orders(rows, ["a", "b", "c"], "c")
        self.both_orders(rows, ["c", "b", "a"], "c")
        self.both_orders(rows, ["c"], "c")
        self.both_orders(rows, ["b", "a"], None)

    def test_two_plain_reports_disagree_without_an_explicit_replacement(self):
        rows = [
            ("a", "assert", "Teal", None),
            ("b", "assert", "Amber", None),
        ]
        for candidates in (["a", "b"], ["b", "a"], ["a"], ["b"]):
            self.both_orders(rows, candidates, None)

    def test_outside_candidate_can_veto_a_checked_correction(self):
        rows = [
            ("a", "assert", "Teal", None),
            ("b", "correct", "Amber", "Teal"),
        ]
        for outside in (
            ("other", "assert", "Lilac", None),
            ("other", "correct", "Lilac", "Teal"),
            ("other", "deny", "Amber", None),
            ("other", "doubt", "Amber", None),
        ):
            self.both_orders(rows + [outside], ["b"], None)

    def test_repeats_do_not_advance_or_revive_a_replaced_value(self):
        old = ("a", "assert", "Teal", None)
        replacement = ("b", "correct", "Amber", "Teal")
        rows = [
            old,
            replacement,
            ("repeat-old", "assert", "Teal", None),
            ("repeat-link", "correct", "Amber", "Teal"),
            old,
            replacement,
        ]
        self.both_orders(rows, ["repeat-old", "repeat-link", "b"], "repeat-link")
        self.both_orders(rows, ["b", "repeat-link", "repeat-old"], "b")
        self.both_orders(rows, ["repeat-old", "a"], None)

    def test_missing_and_misbound_predecessors_leave_the_chain_unsettled(self):
        root = ("a", "assert", "Teal", None)
        for rows, candidate in [
            ([("b", "correct", "Amber", "Teal")], "b"),
            ([root, ("b", "correct", "Amber", "Blue")], "b"),
            ([root, ("b", "correct", "Amber", "teal")], "b"),
            ([root, ("b", "correct", "Amber", "Teal ")], "b"),
            ([root, ("c", "correct", "Lilac", "Amber")], "c"),
            ([root, ("b", "assert", "Amber", None),
              ("outside", "correct", "Amber", "Blue")], "b"),
            ([root, ("outside", "correct", "Amber", "Blue")], "a"),
        ]:
            self.both_orders(rows, [candidate], None)

    def test_a_denial_can_withhold_but_cannot_establish_a_winner(self):
        root = ("a", "assert", "Teal", None)
        correction = ("b", "correct", "Amber", "Teal")
        denial = ("d", "deny", "Teal", None)
        self.both_orders([root, denial], ["a", "d"], None)
        self.both_orders([denial], ["d"], None)
        self.both_orders(
            [root, ("b", "assert", "Amber", None), denial],
            ["b"],
            None,
        )
        self.both_orders([root, correction, denial], ["d", "b"], "b")
        self.both_orders(
            [root, correction, ("d", "deny", None, None)],
            ["b"],
            None,
        )
        for value in (None, "Teal"):
            self.both_orders(
                [root, correction, ("d", "doubt", value, None)],
                ["b"],
                None,
            )

    def test_fresh_confirmation_needs_agreement_and_a_candidate_citation(self):
        fresh = ("c", "confirm", "Amber", None)
        old = ("a", "assert", "Teal", None)
        replacement = ("b", "correct", "Amber", "Teal")
        self.both_orders([fresh], ["c"], "c")
        self.both_orders([fresh], ["absent"], None)
        self.both_orders([old, fresh], ["c"], None)
        self.both_orders([old, replacement, fresh], ["c", "b"], "c")
        self.both_orders([old, replacement, fresh], ["b", "c"], "b")
        restored_old = ("c", "confirm", "Teal", None)
        self.both_orders([old, replacement, restored_old], ["b", "c"], None)

    def test_replacement_cycles_do_not_establish_current_authority(self):
        cycle = [
            ("b", "correct", "Amber", "Teal"),
            ("a", "correct", "Teal", "Amber"),
        ]
        self.both_orders(cycle, ["a", "b"], None)
        self.both_orders(
            cycle + [
                ("root", "assert", "Teal", None),
                ("end", "correct", "Lilac", "Amber"),
            ],
            ["end"],
            None,
        )
        self.both_orders(
            [("root", "assert", "Teal", None), ("same", "correct", "Teal", "Teal")],
            ["same"],
            None,
        )

    def test_explicit_replacements_can_settle_both_live_alternatives(self):
        rows = [
            ("a", "assert", "Teal", None),
            ("b", "assert", "Amber", None),
            ("c", "correct", "Lilac", "Teal"),
        ]
        self.both_orders(rows, ["c"], None)
        self.both_orders(rows + [("d", "correct", "Lilac", "Amber")], ["d", "c"], "d")

    def test_bad_rows_and_conflicting_ids_do_not_release_a_checked_literal(self):
        root = ("a", "assert", "Teal", None)
        for bad in (
            None,
            ("", "deny", "Teal", None),
            ("x", "guess", "Amber", None),
            ("x", "assert", " ", None),
            ("x", "confirm", None, None),
            ("x", "deny", None, "Teal"),
            ("x", "correct", "Amber", None),
            ("a", "assert", "Amber", None),
        ):
            self.both_orders([root, bad], ["a"], None)
        for rows, candidates in ((None, ["a"]), ([], ["a"]), ([root], None), ([root], ["a", {}])):
            self.assertIsNone(select(rows, candidates))
        self.assertEqual(select([root], ["missing", "a", "a"]), "a")
        self.assertIsNone(select([root], []))
