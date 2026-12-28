"""Independent synthetic controls for conservative exclusions."""

import unittest
from unittest.mock import patch

import phrasing
import relevance


QUESTION = "What is my badge colour for Vela in North?"
WALK = ["0", "O", "X", "1", "2", "O", "X", "3"]
LEVELS = ("Arch", "Cliff", "Pier", "Dune", "Bay", "Reef", "Spire")


def qualifiers(path):
    return "".join(f" in {label}" for label in reversed(path))


class RelevanceTests(unittest.TestCase):
    def test_context_includes_target_value_and_order_of_events(self):
        request = phrasing.ask("What is my handle?")
        exact = [(1, phrasing.read("My handle is Wax."))]
        self.assertEqual(relevance.check_activity(request, "tray", exact, 0), "skip")
        self.assertEqual(relevance.check_activity(request, "tray", exact, 2), "hold")
        exact = [(1, phrasing.read("My handle is Tray."))]
        self.assertEqual(relevance.check_activity(request, "tray", exact, 0), "hold")

    def test_complete_closed_activities_are_excluded(self):
        for text in (
            "I washed the tray.",
            "I rinsed the bowl.",
            "I dried the spoon.",
            "I folded the cloth.",
            "I wiped the table.",
            "I dusted the shelf.",
            "I swept the floor.",
        ):
            with self.subTest(text=text):
                self.assertEqual(relevance.classify(QUESTION, text), "skip")

    def test_activity_requires_one_unqualified_action_and_object(self):
        for text in (
            "I washed the tray again.",
            "I washed my tray.",
            "I washed the blue tray.",
            "I washed the tray for Vela.",
            "I washed the tray by the kiosk.",
            "I washed the tray. Scratch that.",
            "I washed the tray, or maybe I did not.",
            "I washed the tray and moved the badge.",
            "I washed the tray, but the answer changed.",
            "I didn't wash the tray.",
            "If I washed the tray.",
            "I think I washed the tray.",
            "I folded the plate.",
            "I washed the badge.",
            "I moved the tray.",
            '"I washed the tray."',
        ):
            with self.subTest(text=text):
                self.assertEqual(relevance.classify(QUESTION, text), "hold")

    def test_only_a_pure_supported_earlier_question_is_excluded(self):
        for text in (
            "What is my badge colour?",
            "Which colour is my badge for Vela in North?",
            "Can you tell me what my tray code is?",
        ):
            with self.subTest(text=text):
                self.assertEqual(relevance.classify(QUESTION, text), "skip")
        for text in (
            "What is my badge detail?",
            "What is my badge colour? My badge colour is Rust.",
            "What is my badge colour that isn't Rust?",
            "What is my not-rust badge colour?",
            "What was my badge colour last month?",
            "What is my badge colour",
            "My badge colour is Rust?",
        ):
            with self.subTest(text=text):
                self.assertEqual(relevance.classify(QUESTION, text), "hold")

    def test_unsupported_or_ambiguous_current_question_holds(self):
        for question in (
            None,
            "What is my badge detail for Vela in North?",
            "What is my not-rust badge colour?",
            "What was my badge colour yesterday?",
        ):
            with self.subTest(question=question):
                result = relevance.explain(question, "I washed the tray.")
                self.assertEqual(result["decision"], "hold")
                self.assertEqual(len(result["traces"]), 1)
                self.assertTrue(result["traces"][0]["passes"][0]["O"]["gaps"])

    def test_independent_properties_need_comparable_scope(self):
        result = relevance.explain(QUESTION, "My badge code for Vela in North is C12.")
        self.assertEqual(result["decision"], "skip")
        self.assertEqual(len(result["traces"]), 3)
        for trace in result["traces"]:
            self.assertEqual(trace["steps"], WALK)
            self.assertEqual(trace["passes"][1]["X"]["defaults"][0]["fate"], "held")
        self.assertEqual(relevance.classify(QUESTION, "My mug size for Vela in North is Small."),
                         "skip")
        for text in (
            "My badge code for Vela is C12.",
            "My badge code for Vela in South is C12.",
            "My badge hue for Vela in North is Rust.",
            "My pass color for Vela in North is Rust.",
            "My badge detail for Vela in North is colour.",
            "My station key for Vela in North is K02.",
            "My mast colour for Vela in North is Copper.",
        ):
            with self.subTest(text=text):
                self.assertIsNotNone(phrasing.read(text))
                self.assertEqual(relevance.classify(QUESTION, text), "keep")

    def test_missing_qualifiers_leave_a_gap_at_every_depth(self):
        question = f"What is my badge colour{qualifiers(LEVELS)}?"
        for missing in range(len(LEVELS)):
            with self.subTest(missing=missing):
                path = LEVELS[:missing] + LEVELS[missing + 1:]
                for field in ("badge colour", "badge code"):
                    result = relevance.explain(question, f"My {field}{qualifiers(path)} is Ash.")
                    self.assertEqual(result["decision"], "keep")
                    self.assertEqual(len(result["traces"]), 8)
                    gap = result["traces"][missing]["passes"][0]["O"]["gaps"]
                    self.assertIn(["identity", str(missing + 1)], gap[0]["missing"])
        self.assertEqual(relevance.classify("What is my badge colour?",
                                           "My badge colour in Spire is Ash."), "keep")

    def test_all_parsed_same_field_reports_are_retained(self):
        for text in (
            "My badge colour for Vela in North is Teal.",
            "My badge colour for Vela in North is Amber.",
            "My badge colour for Vela in South is Amber.",
            "My badge colour is Amber.",
            "My badge colour for Vela in North isn't Teal.",
            "I think my badge colour for Vela in North is Teal.",
            "I changed my badge colour for Vela in North from Teal to Bronze.",
            "I confirm that my badge colour for Vela in North is Bronze.",
        ):
            with self.subTest(text=text):
                self.assertIsNotNone(phrasing.read(text))
                self.assertEqual(relevance.classify(QUESTION, text), "keep")

    def test_adverse_reports_are_retained_even_for_another_field(self):
        for text in (
            "My badge code for Vela in North isn't C12.",
            "My badge code for Vela in North might be C12.",
            "I changed my badge code for Vela in North from C12 to C15.",
            "I confirm that my badge code for Vela in North is C15.",
        ):
            with self.subTest(text=text):
                self.assertIsNotNone(phrasing.read(text))
                result = relevance.explain(QUESTION, text)
                self.assertEqual(result["decision"], "keep")
                decision, = result["traces"][-1]["passes"][1]["X"]["defaults"]
                self.assertEqual(decision["overturned_by"], ["deny-use-on-doubt"])

    def test_ambiguous_assertive_surfaces_cannot_prove_exclusion(self):
        for value in ("non-Teal", "not-C12", "deactivated", "reassigned", "unverified"):
            text = f"My badge code for Vela in North is {value}."
            with self.subTest(text=text):
                self.assertIsNotNone(phrasing.read(text))
                self.assertEqual(relevance.classify(QUESTION, text), "hold")

    def test_a_possible_activity_referent_overturns_the_default_at_every_depth(self):
        narration = "I washed the tray."
        for index in range(len(LEVELS) + 1):
            with self.subTest(index=index):
                path = LEVELS[:index] + ("Tray",) + LEVELS[index + 1:] if index < 7 else LEVELS
                field = "tray colour" if index == 7 else "badge colour"
                result = relevance.explain(f"What is my {field}{qualifiers(path)}?", narration)
                self.assertEqual(result["decision"], "hold")
                self.assertEqual(len(result["traces"]), 8)
                for i, trace in enumerate(result["traces"]):
                    relation = trace["passes"][1]
                    if i == index:
                        blocked, = relation["X"]["defaults"]
                        self.assertEqual(blocked["fate"], "overturned")
                        self.assertIn(["doubt", str(i + 1)], relation["O"]["checked"])
                    elif i < index:
                        self.assertEqual(relation["X"]["defaults"][0]["fate"], "held")
                    else:
                        self.assertTrue(trace["passes"][0]["O"]["gaps"])
        self.assertEqual(relevance.classify("What is my cleaning assignment?", narration), "hold")

    def test_bounded_narration_can_skip_around_a_rare_report(self):
        question = "What is my call sign for Otter in Basin?"
        self.assertEqual(relevance.classify(question, "I washed the tray."), "skip")
        for text in (
            "My call sign for Otter in Basin is Quick Moss.",
            "My call sign for Otter isn't Quick Moss.",
        ):
            self.assertEqual(relevance.classify(question, text), "keep")
        self.assertEqual(relevance.classify(question, "I used to say Quick Moss."), "hold")

    def test_unknown_text_holds_and_explanation_replays(self):
        for text in (None, "", "Scratch that.", "They say it changed.", "There is a problem."):
            with self.subTest(text=text):
                first = relevance.explain(QUESTION, text)
                self.assertEqual(first, relevance.explain(QUESTION, text))
                self.assertEqual(first["decision"], "hold")
                walks = first["traces"]
                self.assertTrue(all(walk["passes"][0]["O"]["gaps"] for walk in walks))

    def test_skip_requires_a_held_engine_decision(self):
        withheld = {"allowed": False, "traces": []}
        with patch.object(relevance.lens_rules, "evaluate", return_value=withheld):
            self.assertEqual(relevance.classify(QUESTION, "I washed the tray."), "hold")
            self.assertEqual(relevance.classify(QUESTION, "My badge code for Vela in North is C12."),
                             "keep")
