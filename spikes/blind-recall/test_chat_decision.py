"""End-to-end eligibility and decision controls without access to a provider."""

import unittest

import chat_decision as trial
import long_panel
import wording_panel


QUESTION = "What is my badge colour for Moss in East?"
FACT = "My badge colour for Moss in East is Azure."


class Decision(unittest.TestCase):
    def compare(self, prompts, question=QUESTION, candidates=None, expected=None):
        turns = trial.proposals(prompts, len(prompts))
        if candidates is None:
            candidates = [row["id"] for row in turns]
        for indexed in (False, True):
            value = trial.decide(question, turns, candidates, indexed=indexed)
            self.assertEqual(value["packet"], expected, (prompts, indexed, value))

    def test_shortlist_only_limits_citations(self):
        self.compare([FACT, "My cup size is Large."], candidates=["1"])
        self.compare([FACT, "I deny that my badge colour for Moss in East is Azure."],
                     candidates=["0"])
        self.compare([FACT, "I deny that my badge colour for Moss in East is AZURE."],
                     candidates=["0"])
        self.compare([FACT, "I think my badge colour in East is Azure."], candidates=["0"])
        self.compare([FACT, "My badge colour for Moss is Red."], candidates=["0"])

    def test_alias_and_unrecognised_objections_still_prevent_release(self):
        for caution in ("My badge hue for Moss in East is Red.",
                        "My pass colour for Moss in East is Scarlet.",
                        "Scratch that.", "I washed the tray, but something changed.",
                        "My badge colour for Moss in East is wrong.",
                        "I confirm my badge colour for Moss in East is wrong."):
            self.compare([FACT, caution], candidates=["0"])

    def test_do_not_discard_unfamiliar_denials_or_assume_an_earlier_reading(self):
        for caution in ("My badge shade for Moss in East is not Azure.",
                        "My badge appearance for Moss in East might be Blue.",
                        "My badge look is not Azure.",
                        "What is my badge detail for Moss in East?"):
            self.compare([FACT, caution], candidates=["0"])
        self.compare([FACT, "My badge hue for Fern in East is Pink."], expected=("0", "Azure"))
        self.compare([FACT, "What is my badge detail for Moss in East?",
                      "My badge detail for Moss in East is colour."], expected=("0", "Azure"))

    def test_reviewer_cross_field_challenges_and_partial_scopes(self):
        for scope in (" for Moss in East", " for Moss", " in East", ""):
            for field in ("appearance", "badge pigmentation", "pass finish", "badge shade"):
                for statement in (f"My {field}{scope} is anything other than Azure.",
                                  f"My {field}{scope} is different from azure.",
                                  f"I changed my {field}{scope} from Azure to Crimson.",
                                  f"My {field}{scope} changed from AZURE to Crimson.",
                                  f"I corrected my {field}{scope} from azure to Gold."):
                    with self.subTest(statement=statement):
                        self.compare([FACT, statement], candidates=["0"])
                        self.compare([FACT, statement])
        self.compare([FACT, "My badge pigmentation for Moss in East is Crimson."])
        self.compare([FACT, "I confirm my badge appearance for Moss in East is Crimson."])
        self.compare(["My panel colour is Azure.", "My panel pigmentation is Gold."],
                     "What is my panel colour?")
        self.compare(["My device finish for Jun is Gold.", "My casing pigment for Jun is Ash."],
                     "What is my device finish for Jun?")

    def test_protect_unscoped_and_compound_values_without_confusing_distinct_paths(self):
        self.compare(["My patch is Lake Blue.",
                      "My pigment for Jet in Port changed from Lake Blue to Plum."],
                     "What is my patch?", ["0"])
        self.compare(["My badge colour is Azure.", "My badge finish is Crimson."],
                     "What is my badge colour?")
        self.compare([FACT, "My badge pigmentation for Moss in West changed from Azure to Red."],
                     expected=("0", "Azure"))
        self.compare([FACT, "My badge code for Moss in East is Birch."], expected=("0", "Azure"))

    def test_unsettled_foreign_correction_cannot_ride_on_a_different_field(self):
        rows = ["My handle is Oak.", "My width for Pine in Port is Narrow.",
                "My width for Pine in Port changed from Narrow to Wide.",
                "I confirm my width for Pine in Port is Wide."]
        self.compare(rows[:-1], "What is my handle?", ["0"])
        self.compare([rows[0], *rows[2:]], "What is my handle?", ["0"])
        self.compare(rows, "What is my handle?", ["0"], ("0", "Oak"))
        self.compare(rows + ["My width for Pine in Port is Narrow."], "What is my handle?", ["0"])

    def test_correction_chain_requires_consistent_subject_roles(self):
        fact = "My handle is Oak."
        for mask in range(8):
            roles = ["for" if mask & (1 << i) else "in" for i in range(3)]
            rows = [fact, f"My width {roles[0]} Pine in Port is Narrow.",
                    f"My width {roles[1]} Pine in Port changed from Narrow to Wide.",
                    f"I confirm my width {roles[2]} Pine in Port is Wide."]
            expected = ("0", "Oak") if mask in (0, 7) else None
            self.compare(rows, "What is my handle?", ["0"], expected)
            self.compare(rows, "What is my handle?", expected=expected)

    def test_shifted_scopes_never_prove_an_objection_unrelated(self):
        for field in ("badge colour", "badge appearance", "badge detail"):
            for scope in ("in East in Campus", "in East in Campus in Region",
                          "in Moss in East", "in East"):
                statement = f"My {field} {scope} is not Azure."
                self.compare([FACT, statement], candidates=["0"])
                self.compare([FACT, statement])
        self.compare([FACT, "My badge detail for Moss in East is colour.",
                      "My badge detail in East in Campus is code."],
                     QUESTION.replace("colour", "detail"))
        self.compare(["My mark for Moss in East in Port is Azure.",
                      "My mark for Moss in Port in County is not Azure."],
                     "What is my mark for Moss in East in Port?")
        self.compare(["My mark in Port in County is Azure.",
                      "My mark in East in Port is not Azure."],
                     "What is my mark in Port in County?")

    def test_gaps_and_duplicates_prevent_release(self):
        for status in ("withdrawn", "erased", "tainted"):
            turns = trial.proposals([FACT, "Unseen."], 2)
            turns[1] = dict(id="1", day=2, status=status)
            self.assertEqual(trial.decide(QUESTION, turns, ["0"])["reason"], "gap")
        self.compare([FACT], candidates=["0", "0"])
        self.compare([FACT], candidates=["absent"])

    def test_binding_selects_a_field_and_cannot_supply_the_answer(self):
        question = QUESTION.replace("colour", "detail")
        binding = "My badge detail for Moss in East is colour."
        self.compare([binding], question)
        self.compare([FACT, binding], question, ["1"])
        self.compare([FACT, binding], question, ["0"], ("0", "Azure"))
        self.compare([FACT, binding, binding.replace("colour", "code")], question, ["0"])
        self.compare([FACT, binding, "My badge detail in East is not colour."], question, ["0"])

    def test_activity_requires_independence_including_source_value(self):
        activity = "I washed the tray."
        self.compare([FACT, activity], expected=("0", "Azure"))
        self.compare([FACT.replace("Azure", "Tray"), activity])
        self.compare([FACT.replace("Moss", "Tray"), activity], QUESTION.replace("Moss", "Tray"))
        self.compare(["My patch for Moss in East is Tray.", activity],
                     "What is my patch for Moss in East?")
        self.compare(["My last activity for Moss is Sewing.", activity],
                     "What is my last activity for Moss?")

    def test_earlier_closed_action_does_not_cancel_a_fresh_unqualified_statement(self):
        question = "What is my handle?"
        report = "My handle is Walnut."
        activity = "I washed the tray."
        self.compare([activity, report], question, expected=("1", "Walnut"))
        self.compare([report, activity], question)
        self.compare(["I might have washed the tray.", report], question)
        self.compare([activity, "My tray handle is Walnut."], "What is my tray handle?")

    def test_clean_confirmation_does_not_remove_a_live_objection(self):
        prompts = [FACT, "I changed my badge colour for Moss in East from Azure to Ink.",
                   "I confirm my badge colour for Moss in East is Ink."]
        self.compare(prompts, expected=("2", "Ink"))
        self.compare(prompts, candidates=["0"])
        self.compare(prompts + [FACT], candidates=["2"])
        self.compare(prompts[1:])

    def test_original_wording_panel_keeps_its_denominators(self):
        totals = trial.panel(wording_panel.cases())
        for arm in ("earlier", "combined", "indexed"):
            result = totals[arm]
            self.assertEqual([result[k] for k in ("supported", "miss", "silent", "unsupported")],
                             [14, 11, 23, 0] if arm == "earlier" else [12, 13, 23, 0])
            self.assertEqual(result["rare", "miss"], 5)

    def test_short_citation_list_and_parser_work_on_the_same_cuts(self):
        from unittest.mock import patch
        import phrasing

        cases = [pair for inputs in long_panel.histories() for pair in trial.review_history(*inputs)]

        def measure(indexed, short):
            totals = dict(supported=0, silent=0, miss=0)
            with patch.object(phrasing, "read", wraps=phrasing.read) as read:
                for request, expected in cases:
                    ids = request["candidates"]
                    if short:
                        ids = ids[-6:]
                    packet = trial.decide(**{**request, "candidates": ids}, indexed=indexed)["packet"]
                    if packet is not None:
                        self.assertEqual(packet, (expected["citation"], expected["answer"]))
                        totals["supported"] += 1
                    else:
                        totals["silent" if expected["answer"] is None else "miss"] += 1
                return totals, read.call_count

        self.assertEqual(measure(True, True)[0], dict(supported=11, silent=11, miss=19))
        exhaustive, full_reads = measure(False, False)
        selective, selected_reads = measure(True, False)
        self.assertEqual(exhaustive, selective)
        self.assertLess(selected_reads, full_reads)

    def test_extended_panels_and_work_skipped(self):
        cases = [pair for inputs in long_panel.histories() for pair in trial.review_history(*inputs)]
        totals = trial.panel(cases)
        for arm, hits in (("earlier", 2), ("readings", 2), ("citation", 25),
                          ("combined", 27), ("indexed", 27)):
            result = totals[arm]
            self.assertEqual([result[k] for k in ("supported", "miss", "silent", "unsupported")],
                             [hits, 30 - hits, 11, 0], arm)
        self.assertEqual(totals["exclusion"]["supported"], 21)
        self.assertEqual(totals["exclusion"]["correction", "unsupported"], 4)
        full, selective = totals["combined"], totals["indexed"]
        self.assertEqual(selective["rare", "supported"], 8)
        self.assertEqual(selective["binding", "supported"], 1)
        self.assertEqual(full["rows"], full["visited"])
        self.assertLess(selective["visited"], full["visited"])
        self.assertGreater(selective["visited"], selective["rows"] - selective["outside"])
