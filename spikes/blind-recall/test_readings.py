"""Local E70-T02 controls using raw synthetic questions and turns."""

import unittest
from unittest.mock import patch

import phrasing
import readings
from walk_trial import inspect


DETAIL = "What is my badge detail for Wren in Coast?"
COLOUR = "What is my badge colour for Wren in Coast?"
CODE = "What is my badge code for Wren in Coast?"


def turn(identifier, text, day=1, status="live"):
    return {"id": identifier, "day": day, "status": status, "text": text}


def binding(identifier, value, day=1):
    return turn(identifier, f"My badge detail for Wren in Coast is {value}.", day)


def defaults(result):
    return result["traces"][-1]["passes"][-1]["X"].get("defaults", [])


class ReadingsTests(unittest.TestCase):
    def test_supported_questions_pass_through_and_unknown_forms_stay_unknown(self):
        for question in (COLOUR, CODE, "What's my locker code?", "What is my badge clr?"):
            with self.subTest(question=question):
                self.assertEqual(readings.propose(question), (question,))
                self.assertEqual(readings.choose(question, []), question)
        for question in (
            "",
            None,
            "Maybe what is my badge detail?",
            "Which hue is my badge holder?",
            "Which hue is my badge for Wren on day 7?",
        ):
            with self.subTest(question=question):
                self.assertEqual(readings.propose(question), ())
                self.assertIsNone(readings.choose(question, []))

    def test_unambiguous_restatements_and_question_only_alternatives(self):
        published = "What is my badge detail for Cedar in West?"
        expected = (
            "What is my badge colour for Cedar in West?",
            "What is my badge code for Cedar in West?",
        )
        self.assertEqual(readings.propose(published), expected)
        self.assertEqual(readings.propose(DETAIL), (COLOUR, CODE))
        for question in (
            "Which hue is my badge for Cedar in West?",
            "What is the hue of my badge for Cedar in West?",
            "What is my badge hue for Cedar in West?",
        ):
            with self.subTest(question=question):
                self.assertEqual(readings.propose(question), expected[:1])
                self.assertEqual(readings.choose(question, []), expected[0])
        prefixed = "For Badge Detail in Coast, which badge detail do I use?"
        self.assertEqual(
            tuple(phrasing.ask(text) for text in readings.propose(prefixed)),
            ((("coast", "badge detail"), "badge colour"),
             (("coast", "badge detail"), "badge code")),
        )
        self.assertEqual(
            tuple(phrasing.ask(text) for text in readings.propose(
                "In Coast, for Wren, which hue is my badge?"
            )),
            ((("coast", "wren"), "badge colour"),),
        )

    def test_answers_cannot_substitute_for_a_binding(self):
        history = [
            turn("colour", "My badge colour for Wren in Coast is Bronze."),
            turn("code", "My badge code for Wren in Coast is 067."),
        ]
        self.assertIsNone(readings.choose(DETAIL, history))
        unsupported = readings._evaluate(readings.propose(DETAIL), history)
        self.assertEqual(len(unsupported), 2)
        for _, result in unsupported:
            self.assertFalse(result["allowed"])
            self.assertFalse(defaults(result))
            constraint = result["traces"][0]["passes"][0]["O"]
            self.assertTrue(constraint["gaps"])
        with_binding = history + [binding("bind", "colour", 2)]
        self.assertEqual(readings.choose(DETAIL, with_binding), COLOUR)
        self.assertEqual(readings.propose(DETAIL), (COLOUR, CODE))

    def test_binding_names_and_repeats(self):
        for value in ("colour", "Color", "badge colour", "badge color"):
            with self.subTest(value=value):
                self.assertEqual(readings.choose(DETAIL, [binding("one", value)]), COLOUR)
        for value in ("code", "badge code"):
            with self.subTest(value=value):
                self.assertEqual(
                    readings.choose(DETAIL, [binding("one", value), binding("again", value, 2)]),
                    CODE,
                )
        for value in ("clr", "col", "c", "number", "017"):
            with self.subTest(value=value):
                self.assertIsNone(readings.choose(DETAIL, [binding("abbr", value)]))
        self.assertIsNone(readings.choose(DETAIL, [binding("one", "colour"), binding("two", "Color")]))

    def test_competition_really_overturns_existing_support_in_engine(self):
        history = [binding("one", "colour"), binding("two", "code", 2)]
        calls = readings._evaluate(readings.propose(DETAIL), history)
        self.assertEqual([text for text, _ in calls], [COLOUR, CODE])
        for _, result in calls:
            self.assertFalse(result["allowed"])
            self.assertEqual(len(result["traces"]), 3)
            (default,) = defaults(result)
            self.assertEqual(default["fate"], "overturned")
            self.assertEqual(default["overturned_by"], ["deny-use-on-doubt"])
        self.assertIsNone(readings.choose(DETAIL, history))

    def test_denial_and_doubt_keep_their_roles(self):
        one = binding("binding", "colour")
        for text in (
            "My badge detail for Wren in Coast is not colour.",
            "My badge detail for Wren in Coast is not color.",
            "My badge detail for Wren in Coast is not clr.",
            "I suspect my badge detail for Wren in Coast is code.",
            "I don't know what my badge detail is for Wren in Coast.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(readings.choose(DETAIL, [one, turn("caution", text, 2)]))
        self.assertEqual(
            readings.choose(
                DETAIL, [one, turn("other", "My badge detail for Wren in Coast is not code.", 2)]
            ),
            COLOUR,
        )
        self.assertIsNone(readings.choose(
            DETAIL, [turn("only-denial", "My badge detail for Wren in Coast is not code.")]
        ))

    def test_supported_correction_uses_transition_and_requires_a_live_predecessor(self):
        old = binding("old", "colour")
        change = turn("new", "I changed my badge detail for Wren in Coast from colour to code.", 2)
        self.assertIsNone(readings.choose(DETAIL, [change]))
        self.assertEqual(readings.choose(DETAIL, [old, change]), CODE)
        self.assertIsNone(readings.choose(DETAIL, [old, change, binding("repeat-old", "colour", 3)]))
        self.assertIsNone(readings.choose(DETAIL, [
            binding("wrong", "color"),
            change,
        ]))
        first, second = readings._evaluate(readings.propose(DETAIL), [old, change])
        self.assertEqual(defaults(first[1])[0]["fate"], "overturned")
        self.assertTrue(second[1]["allowed"])
        self.assertEqual(second[1]["traces"][-1]["steps"][-4:], ["6", "O", "X", "7"])

    def test_partial_scopes_and_omitted_middle_qualifiers_withhold(self):
        question = "What is my badge detail for Wren in Annex in Coast?"
        exact = turn("same", "My badge detail for Wren in Annex in Coast is colour.")
        for text in (
            "My badge detail is code.",
            "My badge detail for Wren in Coast is not colour.",
            "My badge detail in Coast is code.",
            "My badge detail for Wren in Inner in Annex in Coast is code.",
        ):
            with self.subTest(text=text):
                partial = turn("partial", text, 2)
                self.assertIsNone(readings.choose(question, [partial]))
                self.assertIsNone(readings.choose(question, [exact, partial]))
        self.assertIsNone(readings.choose(
            DETAIL, [turn("role", "My badge detail in Wren in Coast is colour.")]
        ))

    def test_near_names_and_unrelated_fields_cannot_choose_or_block(self):
        close = [
            turn("near", "My badge detail for Wrenn in Coast is code."),
            turn("peer", "My badge detail for Wren in Other Coast is code."),
            turn("different-field", "My locker code for Wren in Coast is 067."),
        ]
        self.assertIsNone(readings.choose(DETAIL, close))
        self.assertEqual(readings.choose(DETAIL, close + [binding("exact", "colour", 2)]), COLOUR)

    def test_unavailable_text_is_opaque_and_names_no_binding(self):
        live = binding("live", "colour")
        for state in ("withdrawn", "erased", "tainted"):
            with self.subTest(state=state):
                unavailable = turn("blocked", "OPAQUE", day=2, status=state)
                with patch("readings.phrasing.read", wraps=phrasing.read) as parse:
                    self.assertIsNone(readings.choose(DETAIL, [live, unavailable]))
                    self.assertEqual([c.args for c in parse.call_args_list], [(live["text"],)])
                self.assertIsNone(readings.choose(DETAIL, [unavailable]))

    def test_invalid_cut_cannot_narrow_alternatives(self):
        live = binding("live", "colour", day=2)
        for broken in (
            [live, binding("live", "code", day=3)],
            [live, binding("backwards", "code", day=1)],
            [dict(live, day=True)],
            [dict(live, status="unknown")],
            [dict(live, text=None)],
            None,
        ):
            with self.subTest(broken=broken):
                self.assertIsNone(readings.choose(DETAIL, broken))

    def test_literal_unicode_span_is_checked_without_rewriting_source(self):
        question = "What is my badge detail for Café in Coast?"
        leading = "For Cafe\u0301 in Coast, I confirm: my badge detail is "
        row = turn("raw", leading + "Colour.")
        reading = phrasing.read(row["text"])
        lo, hi = reading["span"]
        self.assertEqual((lo, hi), (len(leading), len(leading) + 6))
        self.assertEqual(row["text"][lo:hi], "Colour")
        self.assertEqual(readings.choose(question, [row]), readings.propose(question)[0])
        with patch("readings.phrasing.read", return_value=dict(reading, span=(lo - 1, hi - 1))):
            self.assertIsNone(readings.choose(question, [row]))
        self.assertEqual(row["text"], leading + "Colour.")

    def test_off_shortlist_objections_still_count_at_both_checks(self):
        one = binding("binding", "colour")
        answer = turn("answer", "My badge colour for Wren in Coast is Brónze.")
        candidates = ["answer"]
        seen = [one, answer]
        self.assertEqual(readings.choose(DETAIL, seen), COLOUR)
        self.assertEqual(inspect(COLOUR, seen, candidates)[0], ("answer", "Brónze"))
        different_binding = binding("not-retrieved", "code", 2)
        self.assertNotIn(different_binding["id"], candidates)
        self.assertIsNone(readings.choose(DETAIL, seen + [different_binding]))

        other_answer = turn("off-list-dissent", "My badge colour for Wren in Coast is Slate.", 2)
        whole_cut = seen + [other_answer]
        selected = readings.choose(DETAIL, whole_cut)
        self.assertEqual(selected, COLOUR)
        self.assertEqual(inspect(selected, whole_cut, candidates)[0], None)

    def test_unknown_and_binding_only_are_left_to_release_checker(self):
        one = binding("binding", "colour")
        self.assertEqual(readings.choose(DETAIL, [one]), COLOUR)
        self.assertEqual(inspect(COLOUR, [one], ["binding"])[0], None)
        unknown = turn("unknown", "Scratch that for Wren.", 2)
        answer = turn("answer", "My badge colour for Wren in Coast is Bronze.")
        whole_cut = [one, answer, unknown]
        selected = readings.choose(DETAIL, whole_cut)
        self.assertEqual(selected, COLOUR)
        self.assertEqual(inspect(selected, whole_cut, ["answer"])[0], None)


if __name__ == "__main__":
    unittest.main()
