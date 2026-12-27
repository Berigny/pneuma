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
                             [14, 11, 23, 0])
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
        for arm, hits in (("earlier", 2), ("readings", 2), ("citation", 26),
                          ("combined", 29), ("indexed", 29)):
            result = totals[arm]
            self.assertEqual([result[k] for k in ("supported", "miss", "silent", "unsupported")],
                             [hits, 30 - hits, 11, 0], arm)
        self.assertEqual(totals["exclusion"]["supported"], 22)
        self.assertEqual(totals["exclusion"]["correction", "unsupported"], 4)
        full, selective = totals["combined"], totals["indexed"]
        self.assertEqual(selective["rare", "supported"], 8)
        self.assertEqual(selective["binding", "supported"], 2)
        self.assertEqual(full["rows"], full["visited"])
        self.assertLess(selective["visited"], full["visited"])
        self.assertGreater(selective["visited"], selective["rows"] - selective["outside"])
