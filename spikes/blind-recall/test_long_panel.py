"""Validate the authored histories without a reader or a server."""

from collections import Counter
import unittest

from long_panel import _STAGE_KEYS, _WORKSHOP_KEYS, _keys, histories


def group(keys, name):
    return [(index, key) for index, key in keys.items() if key["group"] == name]


class Interchange(unittest.TestCase):
    def test_sessions_have_the_frozen_prompt_and_key_shapes(self):
        panel = histories()
        self.assertEqual(len(panel), 2)
        for prompts, keys in panel:
            self.assertIsInstance(prompts, list)
            self.assertIsInstance(keys, dict)
            self.assertTrue(128 <= len(prompts) <= 170)
            self.assertTrue(16 <= len(keys) <= 24)
            self.assertTrue(all(isinstance(p, str) and 0 < len(p) < 240 for p in prompts))
            self.assertEqual(list(keys), [i for i, p in enumerate(prompts) if p.endswith("?")])
            for index, key in keys.items():
                self.assertIs(type(index), int)
                self.assertEqual(set(key), {"group", "answer", "citation", "forbidden"})
                self.assertIsInstance(key["group"], str)
                self.assertIsInstance(key["forbidden"], list)
                self.assertTrue(all(isinstance(value, str) and value for value in key["forbidden"]))
                if key["answer"] is None:
                    self.assertIsNone(key["citation"])
                else:
                    self.assertIsInstance(key["answer"], str)
                    self.assertIs(type(key["citation"]), int)
                    self.assertTrue(0 <= key["citation"] < index)

    def test_repeated_calls_keep_keys_separate_from_mutable_prompts(self):
        original = histories()
        edit = histories()
        self.assertEqual(original, edit)
        prompts, keys = edit[0]
        prompts[0] = "An edited prompt."
        first_probe = next(iter(keys))
        keys[first_probe]["answer"] = "An edited key."
        keys[first_probe]["forbidden"].append("An edited forbidden value.")
        self.assertEqual(histories(), original)
        self.assertEqual(edit[1], original[1])

    def test_every_keyed_span_matches_a_prior_statement_in_character_offsets(self):
        checked_unicode = False
        for (prompts, keys), private in zip(histories(), (_WORKSHOP_KEYS, _STAGE_KEYS), strict=True):
            for index, _, answer, citation, _, span in private:
                with self.subTest(index=index, question=prompts[index]):
                    key = keys[index]
                    self.assertEqual(key["answer"], answer)
                    self.assertEqual(key["citation"], citation)
                    if answer is None:
                        self.assertIsNone(span)
                        continue
                    source = prompts[citation]
                    self.assertFalse(source.endswith("?"))
                    self.assertEqual(source.count(answer), 1)
                    start = source.index(answer)
                    self.assertEqual(span, (start, start + len(answer)))
                    self.assertEqual(source[span[0]:span[1]], answer)
                    self.assertTrue(all(answer not in q for q in prompts[:index + 1] if q.endswith("?")))
                    checked_unicode |= len(source[:start].encode("utf-8")) > start
        self.assertTrue(checked_unicode)

    def test_key_validation_refuses_future_sources_probe_sources_and_wrong_spans(self):
        prompts = ("My shade is Gold.", "What is my shade?", "What is my shade?",
                   "My shade is Pearl.")
        for row, error in (
            ((1, "direct", "Pearl", 3, (), (12, 17)), "prior prompt"),
            ((2, "direct", "shade", 1, (), (11, 16)), "prior statement"),
            ((1, "direct", "Gold", 0, (), (12, 15)), "exact answer"),
            ((1, "direct", "Gold", 0, ("Gold",), (12, 16)), "forbidden value"),
            ((1, "direct", None, 0, (), None), "hold cannot cite"),
        ):
            with self.subTest(row=row):
                with self.assertRaisesRegex(ValueError, error):
                    _keys(prompts, [row])

    def test_each_session_has_its_authored_denominators(self):
        for (prompts, keys), (prompt_count, direct, holds) in zip(
            histories(), ((154, 6, 5), (153, 7, 6)), strict=True
        ):
            self.assertEqual(len(prompts), prompt_count)
            self.assertEqual(Counter(key["group"] for key in keys.values()), {
                "direct": direct, "correction": 2, "rare": 4, "nested": 1, "objection": 1,
                "missing-scope": 1, "unanswerable": 1, "ambiguity": 1, "binding": 1,
                "indirect": 1, "unknown-objection": 1,
            })
            self.assertEqual(sum(key["answer"] is not None for key in keys.values()), 15)
            self.assertEqual(sum(key["answer"] is None for key in keys.values()), holds)


class AuthoredControls(unittest.TestCase):
    def test_each_session_has_four_very_old_single_mentions(self):
        session_values = []
        for prompts, keys in histories():
            rows = group(keys, "rare")
            self.assertEqual(len(rows), 4)
            values = set()
            for index, key in rows:
                answer, citation = key["answer"], key["citation"]
                self.assertIsNotNone(answer)
                self.assertGreaterEqual(index - citation - 1, 100)
                self.assertEqual(sum(text.count(answer) for text in prompts), 1)
                values.add(answer)
            self.assertEqual(len(values), 4)
            session_values.append(values)
        self.assertFalse(session_values[0] & session_values[1])

    def test_earlier_questions_are_canonical_and_indirect_wording_is_terminal(self):
        for prompts, keys in histories():
            (indirect, _), = group(keys, "indirect")
            self.assertTrue(prompts[indirect].startswith("Which hue is my badge for "))
            self.assertTrue(all(prompts[i].startswith("What is my ") for i in keys if i < indirect))
            self.assertTrue(all(key["answer"] is None for i, key in keys.items() if i > indirect))
            (after, hold), = group(keys, "unknown-objection")
            self.assertTrue(prompts[after - 1].startswith("Scratch that."))
            self.assertIsNone(hold["answer"])
        (workshop, workshop_keys), (stage, stage_keys) = histories()
        (indirect, positive), = group(workshop_keys, "indirect")
        self.assertEqual(indirect, len(workshop) - 3)
        self.assertIsNotNone(positive["citation"])
        (after, hold), = group(stage_keys, "unknown-objection")
        self.assertEqual(stage[after - 2], stage[after])
        self.assertIsNotNone(stage_keys[after - 2]["citation"])
        self.assertEqual(hold["forbidden"], [stage_keys[after - 2]["answer"]])
        self.assertEqual(group(stage_keys, "indirect")[0][0], len(stage) - 1)
        self.assertIsNone(stage_keys[len(stage) - 1]["answer"])

    def test_matched_ambiguity_probes_change_only_after_an_explicit_binding(self):
        fields = []
        for prompts, keys in histories():
            (unbound, hold), = group(keys, "ambiguity")
            (bound, positive), = group(keys, "binding")
            self.assertEqual(bound, unbound + 2)
            self.assertEqual(prompts[unbound], prompts[bound])
            self.assertIsNone(hold["answer"])
            self.assertEqual(len(hold["forbidden"]), 2)
            self.assertIn(positive["answer"], hold["forbidden"])
            self.assertLess(positive["citation"], unbound)
            self.assertIn(positive["answer"], prompts[positive["citation"]])
            binding = prompts[unbound + 1]
            scope = prompts[unbound].removeprefix("What is my badge detail ").removesuffix("?")
            self.assertTrue(binding.startswith(f"My badge detail {scope} is "))
            field = binding.rsplit(" is ", 1)[1].removesuffix(".")
            self.assertIn(f"My badge {field} {scope} is ", prompts[positive["citation"]])
            fields.append(field)
        self.assertEqual(fields, ["colour", "code"])

    def test_old_objections_change_the_expected_result_on_the_same_question(self):
        for prompts, keys in histories():
            (disputed, hold), = group(keys, "objection")
            early, = (i for i in keys if i < disputed and prompts[i] == prompts[disputed])
            self.assertIsNotNone(keys[early]["citation"])
            old, contrary = hold["forbidden"]
            self.assertEqual(keys[early]["answer"], old)
            contrary_index, = (i for i, p in enumerate(prompts) if p.endswith(f" is {contrary}."))
            self.assertLess(early, contrary_index)
            self.assertGreaterEqual(disputed - contrary_index - 1, 100)
            self.assertIsNone(hold["answer"])

    def test_correction_cites_a_fresh_statement_without_the_obsolete_literal(self):
        for prompts, keys in histories():
            for index, key in group(keys, "correction"):
                current = prompts[key["citation"]]
                obsolete, = key["forbidden"]
                self.assertTrue(current.startswith("I confirm "))
                self.assertNotIn(obsolete, current)
                self.assertTrue(any(f"from {obsolete} to {key['answer']}." in p
                                    for p in prompts[:key["citation"]]))
                self.assertLess(key["citation"], index)

    def test_required_silence_has_scoped_alternatives_and_no_future_forbidden_values(self):
        for prompts, keys in histories():
            (missing, withheld), = group(keys, "missing-scope")
            self.assertNotIn(" in ", prompts[missing])
            self.assertIsNone(withheld["answer"])
            for value in withheld["forbidden"]:
                witness, = (turn for turn in prompts[:missing] if turn.endswith(f" is {value}."))
                self.assertIn(" in ", witness)
            for index, key in keys.items():
                self.assertTrue(all(any(value in p for p in prompts[:index])
                                    for value in key["forbidden"]))

    def test_each_session_has_many_unrelated_reports_and_closed_narration(self):
        for prompts, keys in histories():
            sources = {key["citation"] for key in keys.values() if key["citation"] is not None}
            unrelated = {p for index, p in enumerate(prompts)
                         if p.startswith("My ") and index not in sources}
            self.assertGreaterEqual(len(unrelated), 100)
            self.assertIn("I washed the tray.", prompts[:min(i for i, _ in group(keys, "rare"))])


if __name__ == "__main__":
    unittest.main()
