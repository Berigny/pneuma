"""Synthetic controls for literal delivery from one checked cut."""

import unittest

import delivery


QUESTION = "What is my badge colour for Loom in Depot in Port?"
FACT = "My badge colour for Loom in Depot in Port is Saffron."


def rows(*texts):
    return [
        {"id": f"prompt-{i}", "day": i + 1, "status": "live", "text": text}
        for i, text in enumerate(texts)
    ]


class DeliveryTests(unittest.TestCase):
    def assert_cited(self, result, source, value):
        self.assertIsNotNone(result)
        start = source["text"].rindex(value)
        end = start + len(value)
        self.assertEqual(result["value"], value)
        self.assertEqual(result["evidence"], {
            "id": source["id"], "start": start, "end": end, "quote": value,
        })
        self.assertEqual(source["text"][start:end], value)

    def test_assertion_returns_only_the_contract_keys_and_exact_span(self):
        cut = rows("  My badge color is   Saffron.  ")
        answer = delivery.confirm("What is the color of my badge?", cut, ["prompt-0"])
        self.assert_cited(answer, cut[0], "Saffron")
        self.assertEqual(set(answer), {"subject", "attribute", "field", "scope", "value", "evidence"})
        self.assertEqual(answer["subject"], "badge")
        self.assertEqual(answer["attribute"], "colour")
        self.assertEqual(answer["field"], "badge colour")
        self.assertEqual(answer["scope"], [])

    def test_nested_scope_in_canonical_order_with_subject_last(self):
        cut = rows("For Loom, my badge colour in Depot in Port is Saffron.")
        question = "In Port, in Depot, what is my badge colour for Loom?"
        answer = delivery.confirm(question, cut, ["prompt-0"])
        self.assert_cited(answer, cut[0], "Saffron")
        self.assertEqual(answer["scope"], [
            {"role": "place", "label": "port"},
            {"role": "place", "label": "depot"},
            {"role": "subject", "label": "loom"},
        ])

    def test_property_suffix_alone_does_not_create_a_subject(self):
        answer = delivery.confirm("What is my first name?", rows("My first name is Clover."), ["prompt-0"])
        self.assertEqual((answer["subject"], answer["attribute"]), ("first name", "value"))

    def test_place_only_does_not_assign_a_subject(self):
        cut = rows("My press shape in Depot in Port is Oval.")
        answer = delivery.confirm("What is my press shape in Depot in Port?", cut, ["prompt-0"])
        self.assert_cited(answer, cut[0], "Oval")
        self.assertEqual(answer["scope"], [
            {"role": "place", "label": "port"}, {"role": "place", "label": "depot"},
        ])

    def test_original_unicode_quote_uses_character_offsets(self):
        cut = rows("In Mo\u0302le, my dial colour for Zoe\u0308 is Cafe\u0301.")
        answer = delivery.confirm("What is my dial colour for Zoë in Môle?", cut, ["prompt-0"])
        self.assert_cited(answer, cut[0], "Cafe\u0301")
        self.assertEqual(answer["scope"], [
            {"role": "place", "label": "môle"}, {"role": "subject", "label": "zoë"},
        ])
        self.assertNotEqual(answer["evidence"]["end"],
                            len(cut[0]["text"][:answer["evidence"]["end"]].encode("utf8")))

    def test_single_field_and_indivisible_phrase_get_value_attribute(self):
        for field, value in (("ink", "Indigo"), ("emergency contact", "Linden"),
                             ("colour", "Violet"), ("tag holder", "Birch")):
            with self.subTest(field=field):
                cut = rows(f"My {field} is {value}.")
                answer = delivery.confirm(f"What is my {field}?", cut, ["prompt-0"])
                self.assert_cited(answer, cut[0], value)
                self.assertEqual((answer["subject"], answer["attribute"], answer["field"]),
                                 (field, "value", field))

    def test_definite_property_preserves_a_multiword_subject(self):
        cut = rows("My sample paper weight is 90 gsm.")
        answer = delivery.confirm("What is my sample paper weight?", cut, ["prompt-0"])
        self.assert_cited(answer, cut[0], "90 gsm")
        self.assertEqual((answer["subject"], answer["attribute"]), ("sample paper", "weight"))

    def test_correction_quotes_only_the_new_literal(self):
        question = "What is my workbench label?"
        old = "My workbench label is Hazel."
        update = "Correction: my workbench label was Hazel, now it is Linden."
        cut = rows(old, update)
        answer = delivery.confirm(question, cut, ["prompt-0", "prompt-1"])
        self.assert_cited(answer, cut[1], "Linden")
        self.assertNotIn("Hazel", repr(answer))
        self.assertIsNone(delivery.confirm(question, cut, ["prompt-0"]))
        self.assertIsNone(delivery.confirm(question, rows(update), ["prompt-0"]))
        self.assertIsNone(delivery.confirm(question, rows(update, old), ["prompt-0", "prompt-1"]))

    def test_clean_confirmation_preferred_with_both_sources_permitted(self):
        cut = rows("My crate label is Birch.", "My crate label changed from Birch to Maple.",
                   "I confirm my crate label is Maple.")
        answer = delivery.confirm("What is my crate label?", cut, ["prompt-1", "prompt-2"])
        self.assert_cited(answer, cut[2], "Maple")

    def test_binding_resolves_question_but_cannot_supply_answer(self):
        question = QUESTION.replace("colour", "detail")
        binding = FACT.replace("colour", "detail").replace("Saffron", "colour")
        conflict = binding.replace("is colour", "is code")
        self.assertIsNone(delivery.confirm(question, rows(FACT), ["prompt-0"]))
        cut = rows(FACT, binding)
        answer = delivery.confirm(question, cut, ["prompt-0"])
        self.assert_cited(answer, cut[0], "Saffron")
        self.assertEqual(answer["field"], "badge colour")
        self.assertIsNone(delivery.confirm(question, cut, ["prompt-1"]))
        self.assertIsNone(delivery.confirm(question, rows(FACT, binding, conflict), ["prompt-0"]))

    def test_changed_role_with_same_labels_holds(self):
        as_place = FACT.replace("for Loom", "in Loom")
        self.assertIsNone(delivery.confirm(QUESTION, rows(as_place), ["prompt-0"]))
        self.assertIsNone(delivery.confirm(QUESTION, rows(FACT, as_place), ["prompt-0"]))

    def test_shifted_label_cannot_clear_a_conflict(self):
        shift = "My badge colour for Port in Depot in Loom is Scarlet."
        self.assertIsNone(delivery.confirm(QUESTION, rows(FACT, shift), ["prompt-0"]))

    def test_denials_and_disagreement_outside_permissions_still_count(self):
        for objection in ("I deny that my badge colour for Loom in Depot in Port is SAFFRON.",
                          "My badge colour for Loom in Depot in Port is Scarlet.",
                          "My badge colour for Loom in Depot in Port might be Scarlet."):
            with self.subTest(objection=objection):
                self.assertIsNone(delivery.confirm(QUESTION, rows(FACT, objection), ["prompt-0"]))
        self.assertIsNone(delivery.confirm(QUESTION, rows(FACT.replace("is ", "is not ")), ["prompt-0"]))

    def test_unparsed_objection_holds(self):
        cut = rows(FACT, "Scratch that.")
        self.assertIsNone(delivery.confirm(QUESTION, cut, ["prompt-0"]))

    def test_permissions_preserve_order_or_use_row_order_for_a_set(self):
        cut = tuple(rows(FACT, FACT))
        ordered = delivery.confirm(QUESTION, cut, ("prompt-1", "prompt-0"))
        unordered = delivery.confirm(QUESTION, cut, {"prompt-1", "prompt-0"})
        self.assert_cited(ordered, cut[1], "Saffron")
        self.assert_cited(unordered, cut[0], "Saffron")
        self.assertIsNone(delivery.confirm(QUESTION, cut, ()))

    def test_invalid_permission_sets_and_cuts_are_rejected(self):
        cut = rows(FACT)
        for allowed in (None, "prompt-0", [0], [[]], ["unknown"], ["prompt-0", "prompt-0"]):
            with self.subTest(allowed=allowed):
                self.assertIsNone(delivery.confirm(QUESTION, cut, allowed))
        for invalid in (None, "row", [None], [{}], cut * 2, rows(FACT, FACT)[::-1]):
            with self.subTest(cut=invalid):
                self.assertIsNone(delivery.confirm(QUESTION, invalid, ["prompt-0"]))
        for change in ({"status": "withdrawn"}, {"status": "tainted"}, {"status": "erased"},
                       {"day": False}, {"day": 0}, {"id": " "}, {"text": b"report"}):
            with self.subTest(change=change):
                self.assertIsNone(delivery.confirm(QUESTION, [cut[0], {**cut[0], "id": "x", **change}],
                                                   ["prompt-0"]))

    def test_no_source_or_uninterpretable_question_holds(self):
        cut = rows(FACT)
        self.assertIsNone(delivery.confirm(QUESTION, [], []))
        for question in (None, "Why is my badge that colour?", "What is my badge colour or code?"):
            with self.subTest(question=question):
                self.assertIsNone(delivery.confirm(question, cut, ["prompt-0"]))
