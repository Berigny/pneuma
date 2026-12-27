"""Synthetic controls for the typed handoff, with no access to forgotten content."""

import unittest

from continuity_trial import Seen, audit, handoff, panel


class ContinuityComparison(unittest.TestCase):
    def test_all_modes_replay_and_count_every_release_and_loss(self):
        counts = audit()
        self.assertEqual(len(list(panel())), 51)
        for mode, outcomes in counts.items():
            self.assertEqual(sum(outcomes.values()), 51)
            self.assertEqual(outcomes["replacement", "supported"], 1)
            if mode != "surviving":
                self.assertEqual(sum(v for (_, k), v in outcomes.items() if k == "unsafe"), 0)
                self.assertEqual(outcomes["risk", "silent"], 18)
                self.assertEqual(outcomes["local", "withheld"], 16)
        self.assertEqual(counts["surviving"]["risk", "unsafe"], 16)
        self.assertEqual(counts["independent"]["recovery", "supported"], 8)
        self.assertEqual(counts["independent"]["remote", "supported"], 4)
        self.assertEqual(counts["independent"]["remote", "withheld"], 4)
        self.assertEqual(counts["broad"]["remote", "withheld"], 8)

    def test_new_conflicting_statement_and_forward_link_withhold(self):
        first = Seen("a", "n", "live", ("badge", "assert", "Teal", None))
        update = Seen("b", "n", "live", ("badge", "correct", "Amber", "Teal"))
        repeat = Seen("c", "n", "live", first.statement)
        self.assertIsNone(handoff([update, first], "n", "badge", ["b"]))
        self.assertIsNone(handoff([first, update, repeat], "n", "badge", ["b"]))

    def test_only_complete_live_data_can_carry_text(self):
        first = Seen("a", "n", "live", ("badge", "assert", "Teal", None))
        for bad in (Seen("a", "n", "lost"), Seen("b", "s", "lost", first.statement),
                    Seen("c", "n", "confirmed", first.statement), Seen("d", "n", "live")):
            self.assertIsNone(handoff([first, bad], "n", "badge", ["a"]))

    def test_two_possible_erased_histories_give_one_visible_cut(self):
        # The hidden exchange could have concerned either field. It has no
        # surviving field label. Both current questions must be withheld.
        visible = (
            Seen("a", "n", "live", ("badge", "assert", "Teal", None)),
            Seen("b", "n", "live", ("desk", "assert", "Maple", None)),
            Seen("c", "n", "lost"),
        )
        for field in ("badge", "desk"):
            self.assertIsNone(handoff(visible, "n", field, ["a", "b"]))

    def test_outside_candidate_list_and_after_confirmation(self):
        fresh = Seen("r", "n", "confirmed", ("badge", "confirm", "Gray", None))
        contrary = Seen("s", "n", "live", ("badge", "assert", "Green", None))
        self.assertEqual(handoff([Seen("q", "n", "lost"), fresh], "n", "badge", ["r"]),
                         ("r", "Gray"))
        for later in (contrary, Seen("t", "n", "tainted"), Seen("u", None, "gap")):
            self.assertIsNone(handoff([fresh, later], "n", "badge", ["r"]))
