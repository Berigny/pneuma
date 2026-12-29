import unittest

import domain_check as dc
import domain_cycle

A = "My label colour for Coral in Moon Hall is Green."
B = "My label text for Coral in Moon Hall is Yellow."
Q = "Which colour did I use on Coral's label in Moon Hall?"


def project(*lines):
    rows = [dict(text=s, id=str(i), status="live") for i, s in enumerate(lines)]
    return domain_cycle.Projection("fixture", rows)


class Domains(unittest.TestCase):
    def test_schema_is_disjoint_and_complete_on_declared_fields(self):
        self.assertEqual(set(dc.PROPERTIES), set(dc.DOMAINS.values()))
        self.assertEqual(set(dc._HINTS), set(dc.DOMAIN))
        self.assertEqual(sum(map(len, dc.PROPERTIES.values())), len(dc.DOMAIN))

    def test_same_name_and_text_mode_have_distinct_subject_properties(self):
        ledger = project(A, B)
        for e in ledger.entries:
            for domain in dc.PROPERTIES:
                result = ledger.read(domain, e.key, "retrieval")
                if domain == e.key.domain:
                    self.assertEqual(result["source"], e.source)
                else:
                    self.assertIsNone(result)
        self.assertEqual(ledger.ask(Q, "retrieval")["domain"], "visual")
        answer = ledger.ask("What is the label wording for Coral in Moon Hall?", "capture")
        self.assertEqual((answer["domain"], answer["value"]), ("wording", "Yellow"))

    def test_only_a_checked_transition_is_usable(self):
        edit = "My label colour for Coral in Moon Hall changed from Green to Ruby."
        ledger = project(A, B, edit)
        for mode in ("correction", "retrieval"):
            self.assertEqual(ledger.ask(Q, mode)["value"], "Ruby")
        for lines in ((edit,), (A, edit, A), (A, edit.replace("Green", "Pink")),
                      (A, A.replace("Green", "Black")), (A, "I take that back."),
                      (A, "I withdraw my label colour for Coral in Moon Hall.")):
            with self.subTest(lines=lines):
                self.assertIsNone(project(*lines).ask(Q, "retrieval"))
        self.assertIsNone(project(A).ask(Q, "correction"))

    def test_identity_and_proposals_cannot_be_substituted(self):
        for raw in ("2W", "1S", "0", "", "1V. Actually 2", "１V", "1V"):
            r = dc.decide("project", "retrieval", [A, B], Q, raw)
            self.assertEqual(r["direct"]["source"], 1)
            self.assertEqual(r["agreed"], raw == "1V")
        self.assertIsNone(project(A).ask(Q.replace("Moon Hall", "Star Hall"), "retrieval"))
        self.assertIsNone(project(A, A.replace("Moon", "Sun")).ask(
            "Which label colour for Coral?", "retrieval"))
        key = dc.Key("other", "Coral", "Moon Hall", "label colour")
        self.assertIsNone(project(A).read("visual", key, "retrieval"))
        for status in ("withdrawn", "erased", "tainted"):
            with self.assertRaises(ValueError):
                domain_cycle.Projection("x", [dict(id="1", text=A, status=status)])
