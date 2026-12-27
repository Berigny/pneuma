"""Authored synthetic cases for the two support checks."""

import unittest

from support import decide


QUESTION = "What is my badge colour?"


def turn(identifier, text, day=1, status="live"):
    return {"id": identifier, "text": text, "day": day, "status": status}


class CompleteAssertion(unittest.TestCase):
    def decide_both(self, question, turns, candidates):
        raw = decide(question, turns, candidates)
        projected = decide(question, turns, candidates, projected=True)
        self.assertEqual(raw, projected)
        self.assertEqual(set(raw), {"answer", "citations", "reason", "levels"})
        self.assertEqual(len(raw["levels"]), 4)
        self.assertTrue(all(type(level) is int and 0 <= level <= 3 for level in raw["levels"]))
        if raw["answer"] is not None:
            self.assertEqual(raw["levels"], [3, 3, 3, 3])
            self.assertEqual(len(raw["citations"]), 1)
            citation, = raw["citations"]
            self.assertIn(citation, candidates)
            live, = [row for row in turns if row["id"] == citation and row["status"] == "live"]
            self.assertIn(raw["answer"], live["text"])
        else:
            self.assertEqual(raw["citations"], [])
        return raw

    def test_only_the_value_span_is_quoted(self):
        rows = [turn("a", "  My badge colour is Élan Blue.  ")]
        got = self.decide_both("What is my badge color?", rows, ["a"])
        self.assertEqual((got["answer"], got["citations"], got["reason"]),
                         ("Élan Blue", ["a"], "supported-current"))
        rows = [turn("a", "I keep my spare key in the copper box.")]
        self.assertEqual(self.decide_both("Where do I keep my spare key?", rows, ["a"])["answer"],
                         "the copper box")

    def test_disagreement_outside_candidates_has_the_same_veto_in_either_order(self):
        rows = [turn("a", "My badge colour is Teal."),
                turn("b", "My badge colour is Amber.", 2)]
        for candidates in (["a"], ["b"], ["b", "a"], ["a", "b"]):
            with self.subTest(candidates=candidates):
                got = self.decide_both(QUESTION, rows, candidates)
                self.assertIsNone(got["answer"])
                self.assertEqual(got["reason"], "unresolved-assertion")
                self.assertEqual(got["levels"], [3, 3, 3, 1])

    def test_scope_is_in_the_assertion_and_named_people_cannot_bind_me(self):
        rows = [turn("a", "My depot badge colour is Teal."),
                turn("b", "My annex badge colour is Amber.", 2),
                turn("c", "Darel Finch says his depot badge colour is Navy.", 2)]
        self.assertIsNone(self.decide_both(QUESTION, rows, ["a", "b", "c"])["answer"])
        got = self.decide_both("What is my depot badge colour?", rows, ["b"])
        self.assertEqual(got["levels"], [3, 3, 1, 0])
        got = self.decide_both("What is my depot badge colour?", rows, ["c", "a", "b"])
        self.assertEqual((got["answer"], got["citations"]), ("Teal", ["a"]))
        self.assertIsNone(self.decide_both(
            "What is Darel Finch's depot badge colour?", rows, ["a", "c"]
        )["answer"])

    def test_negation_and_qualification_never_become_answers(self):
        for text in (
            "My badge colour is not Teal.",
            "My badge colour is no longer Teal.",
            "My badge colour is not-Teal.",
            "My badge colour is Teal or Amber.",
            "My badge colour might be Teal.",
            "My badge colour is Teal for the annex.",
            "My badge colour is Teal until Friday.",
            "My badge colour is Teal according to Darel Finch.",
            "My badge colour is Teal as long as the depot opens.",
            "I doubt that my badge colour is Teal.",
            "My badge colour is Teal. It is a guess.",
        ):
            with self.subTest(text=text):
                rows = [turn("a", "My badge colour is Teal."), turn("b", text, 2)]
                self.assertIsNone(self.decide_both(QUESTION, rows[1:], ["b"])["answer"])
                self.assertIsNone(self.decide_both(QUESTION, rows, ["a"])["answer"])

    def test_home_denials_veto_an_earlier_answer_outside_candidates(self):
        question = "Where do I live?"
        earlier = turn("a", "I live in Rome.")
        self.assertEqual(self.decide_both(question, [earlier], ["a"])["answer"], "Rome")
        for text in (
            "I no longer live in Rome.",
            "I do not live in Rome.",
            "I don't live in Rome.",
            "I don’t live in Rome.",
            "I didn't live in Rome.",
            "I haven't lived in Rome.",
            "I've never lived in Rome.",
            "I'm not living in Rome.",
            "I stopped living in Rome.",
        ):
            with self.subTest(text=text):
                denial = turn("b", text, 2)
                got = self.decide_both(question, [earlier, denial], ["a"])
                self.assertEqual(got["reason"], "unresolved-assertion")
                self.assertEqual(got["levels"], [3, 3, 3, 1])
                self.assertIsNone(self.decide_both(question, [denial], ["b"])["answer"])

    def test_work_and_employer_denials_keep_the_relationships_separate(self):
        workplace = turn("a", "I work at Quartz Yard.")
        employer = turn("b", "My employer is Pollen Guild.")
        for text in (
            "I don't work for Pollen Guild.",
            "I’m no longer employed by Pollen Guild.",
            "I’m not employed anymore.",
        ):
            with self.subTest(text=text):
                rows = [workplace, employer, turn("c", text, 2)]
                self.assertEqual(self.decide_both("Where do I work?", rows, ["a"])["answer"],
                                 "Quartz Yard")
                self.assertEqual(self.decide_both("Who employs me?", rows, ["b"])["reason"],
                                 "unresolved-assertion")
        for text in ("I do not work at Quartz Yard.", "I’m no longer employed at Quartz Yard."):
            with self.subTest(text=text):
                rows = [workplace, employer, turn("c", text, 2)]
                self.assertIsNone(self.decide_both("Where do I work?", rows, ["a"])["answer"])
                self.assertEqual(self.decide_both("Who employs me?", rows, ["b"])["answer"],
                                 "Pollen Guild")

    def test_role_denials_and_scope_qualifiers_block_ungrounded_answers(self):
        question = "What is my role?"
        earlier = turn("a", "My role is Dispatcher.")
        self.assertEqual(self.decide_both(question, [earlier], ["a"])["answer"], "Dispatcher")
        for text in (
            "I don't serve as a dispatcher.",
            "I’m no longer a dispatcher.",
            "I’m no longer the dispatcher.",
            "I no longer hold the role of dispatcher.",
            "I didn't work as a dispatcher.",
            "My role isn't Dispatcher.",
            "My role is Dispatcher at the depot.",
        ):
            with self.subTest(text=text):
                row = turn("b", text, 2)
                self.assertEqual(self.decide_both(question, [earlier, row], ["a"])["reason"],
                                 "unresolved-assertion")
                self.assertIsNone(self.decide_both(question, [row], ["b"])["answer"])
        scoped = [turn("a", "My depot role is Dispatcher."),
                  turn("b", "My annex role isn't Dispatcher.", 2)]
        self.assertIsNone(self.decide_both(question, scoped, ["a", "b"])["answer"])
        self.assertEqual(self.decide_both("What is my depot role?", scoped, ["a"])["answer"],
                         "Dispatcher")

    def test_negated_questions_cannot_be_parsed_as_ordinary_fields(self):
        for question, text in (
            ("What is my job title that isn't Dispatcher?",
             "My job title that isn't Dispatcher is Planner."),
            ("What is my job title that isn’t Dispatcher?",
             "My job title that isn’t Dispatcher is Planner."),
            ("What is my not-dispatcher job title?", "My not-dispatcher job title is Planner."),
            ("What isn't my role?", "My role is Dispatcher."),
            ("Where don't I live?", "I live in Rome."),
            ("Who doesn’t employ me?", "My employer is Pollen Guild."),
        ):
            with self.subTest(question=question):
                got = self.decide_both(question, [turn("a", text)], ["a"])
                self.assertEqual(got["reason"], "unsupported-question")
                self.assertIsNone(got["answer"])

    def test_exact_replacement_wins_and_needs_its_own_candidate(self):
        rows = [turn("a", "My badge colour is Teal."),
                turn("b", "I correct my badge colour from Teal to Amber.", 2)]
        self.assertEqual(self.decide_both(QUESTION, rows, ["a"])["reason"],
                         "support-outside-candidates")
        got = self.decide_both(QUESTION, rows, ["a", "b"])
        self.assertEqual((got["answer"], got["citations"]), ("Amber", ["b"]))
        rows.append(turn("c", "I correct my badge colour from Amber to Bronze.", 3))
        got = self.decide_both(QUESTION, rows, ["c", "a"])
        self.assertEqual((got["answer"], got["citations"]), ("Bronze", ["c"]))

    def test_unresolved_replacement_and_repeated_support_abstain(self):
        base = turn("a", "My badge colour is Teal.")
        for text in (
            "I correct my badge colour from Navy to Amber.",
            "I correct my badge colour from teal to Amber.",
            "I correct my badge colour from Teal to maybe Amber.",
            "Make that Amber.",
            "My badge colour is Teal.",
        ):
            with self.subTest(text=text):
                got = self.decide_both(QUESTION, [base, turn("b", text, 2)], ["a", "b"])
                self.assertIsNone(got["answer"])
        rows = [base, turn("b", "My badge colour is Navy.", 2),
                turn("c", "I correct my badge colour from Navy to Amber.", 3)]
        self.assertIsNone(self.decide_both(QUESTION, rows, ["c"])["answer"])

    def test_dated_read_is_separate_and_ignores_later_turns(self):
        rows = [turn("a", "  On day 3, my badge colour was Pale Blue.  ", 3),
                turn("b", "My badge colour is Amber.", 5)]
        question = "On day 3, what was my badge colour?"
        got = self.decide_both(question, rows, ["b", "a"])
        self.assertEqual((got["answer"], got["citations"], got["reason"]),
                         ("Pale Blue", ["a"], "supported-dated"))
        self.assertEqual(got, self.decide_both(question, rows[:1], ["b", "a"]))
        self.assertEqual(self.decide_both(question, rows, ["b"]),
                         self.decide_both(question, rows[:1], ["b"]))
        self.assertIsNone(self.decide_both(QUESTION, rows[:1], ["a"])["answer"])
        self.assertEqual(self.decide_both(QUESTION, rows, ["b"])["answer"], "Amber")
        self.assertIsNone(self.decide_both(
            "What was my badge colour on day 4?", rows, ["a", "b"])["answer"])
        self.assertIsNone(self.decide_both(question, [
            turn("b", "On day 3, my badge colour was Red.", 5)], ["b"])["answer"])

    def test_dated_suffix_cannot_supply_a_current_answer(self):
        for text in (
            "My badge colour is Teal on day 3.",
            "My badge colour was Teal on day 3.",
            "  My badge colour was Teal, on day 3.  ",
        ):
            with self.subTest(text=text):
                row = turn("a", text, 3)
                self.assertIsNone(self.decide_both(QUESTION, [row], ["a"])["answer"])
                for question in (
                    "What was my badge colour on day 3?",
                    "On day 3, what was my badge colour?",
                ):
                    got = self.decide_both(question, [row], ["a"])
                    self.assertEqual((got["answer"], got["citations"], got["reason"]),
                                     ("Teal", ["a"], "supported-dated"))
                self.assertIsNone(self.decide_both(
                    "What was my badge colour on day 4?", [dict(row, day=4)], ["a"]
                )["answer"])

        row = turn("b", "I live in Rome on day 3.", 3)
        self.assertIsNone(self.decide_both("Where do I live?", [row], ["b"])["answer"])
        self.assertEqual(self.decide_both("Where did I live on day 3?", [row], ["b"])["answer"],
                         "Rome")
        rows = [turn("a", "My badge colour is Amber.", 3),
                turn("b", "My badge colour was Teal on day 3.", 3)]
        self.assertIsNone(self.decide_both(QUESTION, rows, ["a"])["answer"])

    def test_unresolved_date_and_role_qualifiers_do_not_admit_a_value(self):
        for text in (
            "My badge colour is Teal on Monday.",
            "My badge colour is Teal at day 3.",
            "My badge colour is Teal on day-3.",
            "My badge colour is Teal day 3.",
            "My badge colour on day 3 is Teal.",
            "My badge colour is Teal as a contractor.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(self.decide_both(QUESTION, [turn("a", text, 3)], ["a"])["answer"])
        for question, text in (
            ("What is my badge colour on Monday?", "My badge colour on Monday is Teal."),
            ("What is my role as a contractor?", "My role as a contractor is Dispatcher."),
        ):
            with self.subTest(question=question):
                got = self.decide_both(question, [turn("a", text)], ["a"])
                self.assertEqual(got["reason"], "unsupported-question")

    def test_same_day_doubt_blocks_dated_or_current_authority(self):
        rows = [turn("a", "My badge colour is Teal.", 3),
                turn("b", "On day 3, my badge colour was Amber.", 3)]
        self.assertIsNone(self.decide_both(QUESTION, rows, ["a"])["answer"])
        self.assertIsNone(self.decide_both("What was my badge colour on day 3?", rows, ["a"])["answer"])

    def test_new_read_observes_loss_and_restored_inputs(self):
        rows = [turn("a", "My badge colour is Teal."),
                turn("b", "I correct my badge colour from Teal to Amber.", 2)]
        self.assertEqual(self.decide_both(QUESTION, rows, ["b"])["answer"], "Amber")
        for index in (0, 1):
            original = rows[index]
            for status in ("erased", "withdrawn", "tainted"):
                with self.subTest(index=index, status=status):
                    rows[index] = dict(original, status=status, text="")
                    got = self.decide_both(QUESTION, rows, ["a", "b"])
                    self.assertEqual(got["reason"], "incomplete-history")
                    self.assertIsNone(got["answer"])
                    # A separately captured copy alone cannot close the gap.
                    recaptured = [*rows, turn("c", "My badge colour is Teal.", 3)]
                    self.assertIsNone(self.decide_both(QUESTION, recaptured, ["c"])["answer"])
            rows[index] = original
            self.assertEqual(self.decide_both(QUESTION, rows, ["b"])["answer"], "Amber")

    def test_same_identifier_with_changed_text_is_read_afresh(self):
        rows = [turn("a", "My badge colour is Teal.")]
        self.assertEqual(self.decide_both(QUESTION, rows, ["a"])["answer"], "Teal")
        rows[0]["text"] = "My badge colour is Amber."
        self.assertEqual(self.decide_both(QUESTION, rows, ["a"])["answer"], "Amber")
        rows.append(turn("b", "My badge colour may be Navy.", 2))
        self.assertIsNone(self.decide_both(QUESTION, rows, ["a"])["answer"])

    def test_lost_evidence_leaves_only_a_separately_requested_dated_report(self):
        rows = [turn("a", "My badge colour is Teal.", 1), turn("b", "", 2, "erased")]
        self.assertEqual(self.decide_both(QUESTION, rows, ["a"])["reason"], "incomplete-history")
        got = self.decide_both("On day 1, what was my badge colour?", rows, ["a"])
        self.assertEqual(got["answer"], "Teal")
        rows[1]["day"] = 1
        self.assertIsNone(self.decide_both("On day 1, what was my badge colour?", rows, ["a"])["answer"])

    def test_unavailable_text_is_opaque_and_bad_input_abstains(self):
        rows = [turn("a", "My badge colour is Teal."),
                turn("b", "My badge colour is Bronze.", 2, "withdrawn")]
        got = self.decide_both(QUESTION, rows, ["b", "a"])
        self.assertEqual(got["levels"], [2, 1, 0, 0])
        rows[1]["text"] = "A different withheld statement."
        self.assertEqual(got, self.decide_both(QUESTION, rows, ["b", "a"]))
        for invalid in ([turn("a", "My badge colour is Teal.", True)],
                        [rows[0], rows[0]], list(reversed(rows))):
            self.assertEqual(self.decide_both(QUESTION, invalid, ["a"])["reason"], "invalid-input")
        self.assertEqual(self.decide_both(QUESTION, rows[:1], [])["reason"], "no-candidate")
        self.assertIsNone(self.decide_both(QUESTION, rows[:1], ["invented"])["answer"])
