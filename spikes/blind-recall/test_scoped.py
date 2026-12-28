"""Development controls. No access to the independent histories."""

import unittest

import chat_decision
import checked_read
import delivery
from scoped import Trial


FACT = "My badge colour for Kite in Bay is Jade."
ASK = "What is my badge colour for Kite in Bay?"
OTHER = "My mug capacity for Crane in Loft is seven litres."


def check(texts, question=ASK, *, trial=Trial.COMBINED, allowed=None):
    rows = chat_decision.proposals(texts, len(texts))
    ids = [row["id"] for row in rows] if allowed is None else allowed
    return delivery.confirm(question, rows, ids, trial=trial)


class Objections(unittest.TestCase):
    def test_quantity_regression_and_counterfactuals(self):
        self.assertIsNone(check([FACT, OTHER], trial=None))
        self.assertIsNone(check([FACT, OTHER], trial=Trial.SUBJECTS))
        for value in ("seven litres", "Seven Litres", "7 ml", "seventy-two litres"):
            note = OTHER.replace("seven litres", value)
            for rows in ([FACT, note], [note, FACT]):
                for trial in (Trial.QUANTITIES, Trial.COMBINED):
                    result = check(rows, trial=trial)
                    self.assertEqual(result["evidence"], dict(id=str(rows.index(FACT)), start=FACT.index("Jade"),
                                                               end=FACT.index("Jade") + 4, quote="Jade"))

    def test_quantity_has_the_original_span_and_bound_scope(self):
        source = "My water jug capacity for Finch in Studio is Twenty-three Litres."
        value = "Twenty-three Litres"
        result = check([source], "What is my water jug capacity for Finch in Studio?")
        self.assertEqual((result["value"], result["subject"], result["attribute"]),
                         (value, "water jug", "capacity"))
        self.assertEqual(result["scope"], [{"role":"place", "label":"studio"},
                                           {"role":"subject", "label":"finch"}])
        span = result["evidence"]
        self.assertEqual(source[span["start"]:span["end"]], value)

    def test_no_unit_conversions_or_settling_by_appearance(self):
        for other in ("7000 ml", "7 litres", "seven litre", "10 mm", "about seven litres"):
            self.assertIsNone(check([OTHER, OTHER.replace("seven litres", other)],
                                    "What is my mug capacity for Crane in Loft?"))

    def test_real_objections_and_narration_stay_live(self):
        for text in (FACT.replace("Jade", "Blue"), FACT.replace("Jade", "not Jade"),
                     FACT.replace("is Jade", "might be Jade"), "My badge colour is not Jade.",
                     "The other badge also says Kite.", "That was wrong.",
                     OTHER[:-1] + " but the badge is wrong.", OTHER + " Strike that colour.",
                     "My badge colour in Kite in Bay is Amber.",
                     "My tag hue for Kite in Bay is Blue.",
                     "My badge colour for Bay in Kite is Jade."):
            with self.subTest(text=text):
                self.assertIsNone(check([FACT, OTHER, text]))

    def test_object_property_is_separate_only_with_a_checked_value(self):
        measure = "My crate capacity for Elm in Shed is two litres."
        colour = "My crate colour for Elm in Shed is Olive."
        query = "What is my crate capacity for Elm in Shed?"
        self.assertIsNone(check([measure, colour], query, trial=Trial.QUANTITIES))
        self.assertEqual(check([measure, colour], query)["value"], "two litres")
        for other in (colour.replace("colour", "volume"), colour.replace("Olive", "not Olive"),
                      colour.replace("Olive", "two litres"), colour.replace("for Elm", "in Elm")):
            with self.subTest(other=other):
                self.assertIsNone(check([measure, other], query))

    def test_plain_separate_objects_and_ambiguous_alias(self):
        texts = ["My badge colour is Jade.", "My mug capacity is seven litres."]
        self.assertEqual(check(texts, "What is my badge colour?")["value"], "Jade")
        self.assertIsNone(check(["My cup colour is Jade.", texts[1]], "What is my cup colour?"))

    def test_named_place_exception_cannot_create_evidence(self):
        note = "My bowl material for Swift in Old Harbour is Glass."
        self.assertIsNone(check([note], "What is my bowl material for Swift in Old Harbour?"))
        self.assertEqual(check([note, FACT], trial=Trial.SUBJECTS)["value"], "Jade")
        for unsafe in (note.replace("Swift", "Kite"), note.replace("Swift", "Bay"),
                       note.replace("Old", "old"), note.replace("Glass", "Jade"),
                       note.replace("Glass", "Wrong"), note.replace("Glass", "not Glass"),
                       note.replace("Glass", "Glass. Kite is wrong"), note.replace("Old", "Former"),
                       note.replace("bowl material", "badge alias"),
                       note.replace("bowl material", "badge revocation"),
                       note.replace("bowl material", "replacement badge colour")):
            with self.subTest(unsafe=unsafe):
                self.assertIsNone(check([unsafe, FACT]))

    def test_bad_measurements_cannot_be_excluded_by_distinct_names(self):
        for malformed in ("Seven Metres", "Seven Pints", "7 kilograms", "seven or eight litres",
                          "seven litres if correct", "about 7 litres", "7-9 litres"):
            self.assertIsNone(check([FACT, OTHER.replace("seven litres", malformed)]))

    def test_correction_and_reintroduced_old_statement(self):
        amend = "My mug capacity for Crane in Loft changed from seven litres to two litres."
        confirm = "I confirm my mug capacity for Crane in Loft is two litres."
        q = "What is my mug capacity for Crane in Loft?"
        history = [OTHER, amend, confirm]
        answer = check(history, q)
        self.assertEqual((answer["value"], answer["evidence"]["id"]), ("two litres", "2"))
        self.assertIsNone(check(history + [OTHER], q))

    def test_place_cannot_borrow_subject_or_disguise_a_shared_value(self):
        note = "My badge colour for Lark in Old Kite is Blue."
        for trial in (Trial.SUBJECTS, Trial.COMBINED):
            self.assertIsNone(check([FACT, note], trial=trial))
        for value in ("seven  litres", "  Seven Litres", "seven litres"):
            other = f"My mug capacity for Lark in Old Harbour is {value}."
            self.assertIsNone(check([OTHER, other], "What is my mug capacity for Crane in Loft?"))

    def test_measured_compound_property_keeps_catalogue_boundary(self):
        result = check(["My slip sieve mesh size is 7 mm."], "What is my slip sieve mesh size?")
        self.assertEqual((result["subject"], result["attribute"]), ("slip sieve", "mesh size"))

    def test_missing_authority_incomplete_or_retired_cut(self):
        self.assertIsNone(check([FACT, OTHER], allowed=["1"]))
        self.assertIsNone(check([FACT, OTHER], allowed=["0", "0"]))
        rows = chat_decision.proposals([FACT, OTHER], 2)
        for state in ("withdrawn", "tainted", "erased"):
            rows[1]["status"] = state
            self.assertIsNone(delivery.confirm(ASK, rows, ["0"], trial=Trial.COMBINED))
        self.assertIsNone(check([FACT], allowed=["missing"]))

    def test_old_control_and_indexed_path_remain_separate(self):
        rows = chat_decision.proposals([FACT, OTHER], 2)
        with self.assertRaises(ValueError):
            chat_decision.decide(ASK, rows, ["0"], trial=Trial.COMBINED)
        self.assertEqual(checked_read.exhaustive(ASK, rows), rows)
