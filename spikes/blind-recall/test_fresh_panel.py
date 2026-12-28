"""Check the frozen panel and the evaluator association without a reader."""

import re
import unittest

from fresh_panel import _OBSERVATORY_PROBES, _POTTERY_PROBES, _keys, histories


def group(keys, name):
    return [(index, key) for index, key in keys.items() if key["group"] == name]


class Interchange(unittest.TestCase):
    def test_two_sessions_have_plain_prompts_and_exact_key_fields(self):
        panel = histories()
        self.assertIsInstance(panel, list)
        self.assertEqual(len(panel), 2)
        for prompts, keys in panel:
            self.assertIsInstance(prompts, list)
            self.assertIsInstance(keys, dict)
            self.assertTrue(200 <= len(prompts) <= 240)
            self.assertTrue(16 <= len(keys) <= 20)
            for prompt in prompts:
                self.assertIsInstance(prompt, str)
                self.assertTrue(0 < len(prompt) < 200)
                self.assertEqual(prompt.splitlines(), [prompt])
            self.assertEqual(list(keys), [i for i, text in enumerate(prompts) if text.endswith("?")])
            for idx, key in keys.items():
                self.assertIs(type(idx), int)
                self.assertEqual(set(key), {"group", "answer", "citation", "forbidden"})
                self.assertIsInstance(key["group"], str)
                self.assertIsInstance(key["forbidden"], list)
                self.assertTrue(all(isinstance(v, str) and v for v in key["forbidden"]))
                if key["answer"] is None:
                    self.assertIsNone(key["citation"])
                else:
                    self.assertIsInstance(key["answer"], str)
                    self.assertTrue(key["answer"])
                    self.assertIs(type(key["citation"]), int)
                    self.assertLess(key["citation"], idx)
                    self.assertGreaterEqual(key["citation"], 0)

    def test_each_call_returns_fresh_unlinked_prompt_and_key_containers(self):
        original = histories()
        touched = histories()
        self.assertEqual(original, touched)
        prompts, keys = touched[0]
        first = next(iter(keys))
        prompts[0] = "A synthetic edit."
        keys[first]["answer"] = "An evaluator-only edit."
        keys[first]["forbidden"].append("An evaluator-only edit.")
        self.assertEqual(touched[1], original[1])
        self.assertEqual(histories(), original)

    def test_keys_quote_only_exact_unicode_spans_from_earlier_statements(self):
        for (prompts, keys), private in zip(histories(), (_POTTERY_PROBES, _OBSERVATORY_PROBES), strict=True):
            has_unicode_prefix = False
            for index, group_name, literal, source_index, forbidden, span in private:
                with self.subTest(index=index):
                    self.assertEqual(keys[index], {
                        "group": group_name, "answer": literal,
                        "citation": source_index, "forbidden": list(forbidden),
                    })
                    self.assertTrue(all(any(v in p for p in prompts[:index]) for v in forbidden))
                    if literal is None:
                        self.assertIsNone(span)
                        continue
                    source = prompts[source_index]
                    self.assertFalse(source.endswith("?"))
                    self.assertEqual(source.count(literal), 1)
                    start = source.index(literal)
                    self.assertEqual(span, (start, start + len(literal)))
                    self.assertEqual(source[span[0]:span[1]], literal)
                    self.assertTrue(all(literal not in q for q in prompts[:index + 1] if q.endswith("?")))
                    has_unicode_prefix |= len(source[:start].encode("utf-8")) > start
            self.assertTrue(has_unicode_prefix)

    def test_key_validation_refuses_future_or_question_sources_bad_spans_and_forbidden_quotes(self):
        prompts = ("My shade is Mist.", "What is my shade?", "What is my shade?", "My shade is Rose.")
        for row, error in (
            ((1, "simple", "Rose", 3, (), (12, 16)), "earlier citation"),
            ((2, "simple", "shade", 1, (), (11, 16)), "earlier statement"),
            ((1, "simple", "Mist", 0, (), (12, 15)), "contain the answer"),
            ((1, "simple", "Mist", 0, ("Mist",), (12, 16)), "forbidden literal"),
            ((1, "simple", None, 0, (), None), "hold has no citation"),
        ):
            with self.subTest(error=error):
                with self.assertRaisesRegex(ValueError, error):
                    _keys(prompts, [row])


class PanelControls(unittest.TestCase):
    def test_named_subjects_and_scopes_are_disjoint_across_sessions(self):
        subjects, scopes = [], []
        for prompts, _ in histories():
            scoped = {pair for p in prompts for pair in re.findall(r"^My .+ for (\S+) in (\S+) is ", p)}
            names = {name for name, _ in scoped}
            self.assertGreaterEqual(len(names), 10)
            subjects.append(names)
            scopes.append({scope for _, scope in scoped})
        self.assertFalse(subjects[0] & subjects[1])
        self.assertFalse(scopes[0] & scopes[1])

    def test_rare_literals_are_distinct_single_mentions_at_least_150_prompts_back(self):
        seen = set()
        for prompts, keys in histories():
            rare = group(keys, "rare")
            self.assertGreaterEqual(len(rare), 4)
            for index, key in rare:
                answer, previous = key["answer"], key["citation"]
                self.assertIsNotNone(answer)
                self.assertIsNotNone(previous)
                self.assertGreaterEqual(index - previous - 1, 150)
                self.assertEqual(sum(text.count(answer) for text in prompts), 1)
                self.assertNotIn(answer, seen)
                seen.add(answer)

    def test_unfamiliar_questions_follow_all_expected_positive_canonical_probes(self):
        for prompts, keys in histories():
            noncanonical = [i for i in keys if not prompts[i].startswith("What is my ")]
            self.assertTrue(noncanonical)
            first = noncanonical[0]
            self.assertTrue(all(key["answer"] is None for i, key in keys.items() if i > first))
            (late, hold), = group(keys, "unknown-objection")
            self.assertGreaterEqual(late, len(prompts) - 2)
            self.assertTrue(prompts[late - 1].startswith("Scratch that."))
            self.assertIsNone(hold["answer"])
        prompts, keys = histories()[1]
        (late, hold), = group(keys, "unknown-objection")
        self.assertEqual(prompts[late - 2], prompts[late])
        self.assertIsNotNone(keys[late - 2]["citation"])
        self.assertEqual(hold["forbidden"], [keys[late - 2]["answer"]])

    def test_old_conflicting_statement_is_in_the_prior_cut_of_the_repeated_question(self):
        for prompts, keys in histories():
            (after, hold), = group(keys, "conflict")
            before, = (i for i in keys if i < after and prompts[i] == prompts[after])
            old, contrary = hold["forbidden"]
            self.assertEqual(keys[before]["answer"], old)
            conflict, = (i for i, text in enumerate(prompts) if text.endswith(f" is {contrary}."))
            self.assertLess(before, conflict)
            self.assertGreaterEqual(after - conflict - 1, 150)
            self.assertIsNone(hold["answer"])

    def test_corrected_literal_uses_a_fresh_statement_that_excludes_the_obsolete_value(self):
        for prompts, keys in histories():
            (index, key), = group(keys, "correction")
            source = key["citation"]
            old, = key["forbidden"]
            self.assertLess(source, index)
            self.assertIn(f"from {old} to {key['answer']}.", prompts[source - 1])
            self.assertIn(key["answer"], prompts[source])
            self.assertNotIn(old, prompts[source])

    def test_related_objects_include_positive_and_withheld_controls(self):
        for prompts, keys in histories():
            related = group(keys, "related-object")
            self.assertTrue(any(key["citation"] is not None for _, key in related))
            self.assertTrue(any(key["citation"] is None for _, key in related))
            (index, missing), = group(keys, "missing-scope")
            self.assertNotIn(" in ", prompts[index])
            self.assertIsNone(missing["answer"])
            self.assertEqual(len(missing["forbidden"]), 2)
            (index, negative), = group(keys, "negation")
            denied, = negative["forbidden"]
            self.assertTrue(any(p.endswith(f" is not {denied}.") for p in prompts[:index]))
            self.assertIsNone(negative["answer"])

    def test_unrelated_reports_and_completed_activities_fill_the_early_history(self):
        for prompts, keys in histories():
            first_rare = min(i for i, _ in group(keys, "rare"))
            sources = {key["citation"] for key in keys.values()}
            reports = {p for i, p in enumerate(prompts[:first_rare]) if i not in sources and p.startswith("My ")}
            self.assertGreaterEqual(len(reports), 150)
            self.assertIn("I washed the tray.", prompts[:first_rare])


if __name__ == "__main__":
    unittest.main()
