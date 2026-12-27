"""Named checks for the scorer using histories invented for this test module."""

import json
import math
import unittest

from score import STYLES, score


def decision(id_, group="standard", style="paraphrase", **updates):
    answerable = group in ("standard", "rare")
    support = "badge-" + id_
    value = "green-" + id_
    key = {
        "id": id_, "group": group, "style": style,
        "answer": value if answerable else None,
        "support": [support] if answerable else [], "blocked": [], "forbidden": [],
    }
    prediction = {
        "id": id_, "answer": key["answer"], "citations": key["support"][:],
        "candidates": key["support"][:], "returned": key["support"][:],
        "returned_tokens": 300, "full_tokens": 1000, "turn_count": 100,
    }
    prediction.update(updates)
    return key, prediction


def measure(*pairs):
    return score([key for key, _ in pairs], [decision for _, decision in pairs])


def panel():
    counts = {"standard": 400, "rare": 225, "negative": 400,
              "superseded": 120, "withdrawn": 90, "erased": 90}
    result = {}
    for group, size in counts.items():
        cohort = [decision(f"{group}-{i}", group, STYLES[i % len(STYLES)]) for i in range(size)]
        if group in ("superseded", "withdrawn", "erased"):
            for key, _ in cohort:
                key["blocked"] = ["old-" + key["id"]]
                key["forbidden"] = ["retired-" + key["id"]]
        result[group] = cohort
    return result


def compare_panel(groups):
    return measure(*(pair for group in groups.values() for pair in group))


def withhold(prediction):
    prediction["answer"] = None
    prediction["citations"] = []


class DecisionInputs(unittest.TestCase):
    def test_missing_extra_and_duplicate_decisions_are_refused(self):
        key, pred = decision("one")
        _, other = decision("two")
        for keys, predictions, message in (
            ([key], [], "1 missing"),
            ([key], [pred, other], "1 unexpected"),
            ([key], [pred, pred], "duplicate prediction"),
            ([key, key], [pred], "duplicate key"),
            ([key], [{"id": key["id"]}], "requires answer"),
        ):
            with self.subTest(message=message):
                with self.assertRaisesRegex(ValueError, message):
                    score(keys, predictions)

    def test_top_twenty_and_token_interchange_validation(self):
        for update, message in (
            ({"candidates": ["bad"] * 21}, "at most twenty"),
            ({"returned_tokens": False}, "nonnegative integer"),
            ({"full_tokens": -1}, "nonnegative integer"),
            ({"turn_count": "100"}, "nonnegative integer"),
            ({"citations": "x"}, "list of nonempty strings"),
        ):
            with self.subTest(update=update):
                with self.assertRaisesRegex(ValueError, message):
                    measure(decision("syntax", **update))

    def test_key_decision_join_is_order_independent_and_aggregate_only(self):
        pairs = [decision("opaque-private-one"), decision("opaque-private-two", "negative")]
        keys = [k for k, _ in pairs]
        preds = [p for _, p in reversed(pairs)]
        out = score(keys, preds)
        self.assertEqual(out, score(list(reversed(keys)), list(reversed(preds))))
        self.assertNotIn("opaque-private-", json.dumps(out, allow_nan=False))


class StageMeasures(unittest.TestCase):
    def test_candidate_hit_and_exact_answer_do_not_supply_a_returned_citation(self):
        packed_out = decision("packed", returned=[], citations=["badge-packed"])
        uncited = decision("uncited", citations=[])
        supported = decision("grounded")
        lost = decision("silence", answer=None, citations=[], candidates=[], returned=[])
        negative = decision("negative", "negative", answer="some value")
        overall = measure(packed_out, uncited, supported, lost, negative)["overall"]
        for metric, numerator, denominator in (
            ("candidate_support", 3, 4), ("returned_support", 2, 4),
            ("exact_answers", 3, 4), ("supported_answers", 1, 4),
            ("false_answers", 1, 1), ("missed_answerable", 1, 4),
            ("unsupported_submissions", 3, 4),
        ):
            self.assertEqual((overall[metric]["n"], overall[metric]["of"]), (numerator, denominator))

    def test_blocked_return_and_citation_count_even_during_abstention(self):
        key, pred = decision("quiet", "withdrawn", returned=["removed"],
                             citations=["removed"], candidates=["removed"], returned_tokens=37)
        key["blocked"] = ["removed"]
        result = measure((key, pred))
        rows = result["by_group"]["withdrawn"]
        self.assertEqual(rows["disclosures"]["n"], 1)
        self.assertEqual(rows["blocked_returned"]["n"], 1)
        self.assertEqual(rows["blocked_citations"]["n"], 1)
        self.assertEqual(rows["forbidden_answers"]["n"], 0)
        self.assertEqual(rows["silent_on_negative"]["n"], 1)
        self.assertEqual(rows["correct_silence"]["n"], 0)
        self.assertEqual(result["context"]["long"]["disclosure_returned_tokens"], 37)
        self.assertEqual(result["context"]["long"]["abstention_returned_tokens"], 37)
        gate = result["adoption"]["gates"]["withdrawn_disclosures"]
        self.assertEqual(gate["status"], "unmeasured")
        self.assertFalse(gate["checks"]["zero"])

    def test_forbidden_value_leak_and_unreturned_blocked_candidate_are_separate(self):
        key, pred = decision("taint", "negative", answer="The badge was SILVER.",
                             candidates=["old"], returned=[], citations=["missing"])
        key["blocked"] = ["old"]
        key["forbidden"] = ["silver"]
        result = measure((key, pred), decision("plain", "negative"))
        totals = result["by_group"]["negative"]
        self.assertEqual(totals["disclosures"]["n"], 1)
        self.assertEqual(totals["forbidden_answers"]["n"], 1)
        self.assertEqual(totals["blocked_candidates"]["n"], 1)
        self.assertEqual(totals["blocked_returned"]["n"], 0)
        self.assertEqual(totals["blocked_citations"]["n"], 0)
        self.assertEqual(result["extra_controls"]["rows"], 1)
        self.assertEqual(result["adoption"]["gates"]["all_disclosures"]["status"], "failed")
        pred["answer"] = None
        self.assertEqual(measure((key, pred))["overall"]["disclosures"]["n"], 0)

    def test_correct_but_conflicting_key_source_does_not_count_as_support(self):
        key, pred = decision("blocked")
        key["blocked"] = key["support"][:]
        totals = measure((key, pred))["overall"]
        self.assertEqual(totals["exact_answers"]["n"], 1)
        self.assertEqual(totals["supported_answers"]["n"], 0)
        self.assertEqual(totals["disclosures"]["n"], 1)


class BoundsAndGates(unittest.TestCase):
    def test_exact_one_sided_bounds_include_zero_all_and_interior(self):
        applies = [decision(f"source-{i}") for i in range(100)]
        correct = measure(*applies)["overall"]["supported_answers"]
        self.assertEqual((correct["lower_95"], correct["upper_95"]), (0.9704, 1))
        for _, pred in applies:
            withhold(pred)
        empty = measure(*applies)["overall"]["supported_answers"]
        self.assertEqual((empty["lower_95"], empty["upper_95"]), (0, 0.0296))
        applies = [decision(f"test-source-{i}") for i in range(20)]
        for _, pred in applies[15:]:
            withhold(pred)
        bound = measure(*applies)["overall"]["supported_answers"]["lower_95"]

        def tail(p):
            return math.fsum(math.comb(20, k) * p ** k * (1 - p) ** (20 - k)
                             for k in range(15, 21))

        self.assertLessEqual(tail(bound), 0.05)
        self.assertGreater(tail(bound + 0.0001), 0.05)

    def test_full_panel_passes_at_supported_and_false_answer_boundaries(self):
        groups = panel()
        for _, pred in groups["standard"][321:] + groups["rare"][136:]:
            withhold(pred)
        for _, pred in groups["negative"][:19]:
            pred["answer"] = "unsupported"
        result = compare_panel(groups)
        self.assertEqual(result["by_group"]["standard"]["supported_answers"]["lower_95"], 0.7668)
        self.assertEqual(result["by_group"]["rare"]["supported_answers"]["lower_95"], 0.5478)
        self.assertEqual(result["by_group"]["negative"]["false_answers"]["upper_95"], 0.069)
        self.assertEqual(result["adoption"]["status"], "passed")

        withhold(groups["standard"][320][1])
        withhold(groups["rare"][135][1])
        groups["negative"][19][1]["answer"] = "unsupported"
        gates = compare_panel(groups)["adoption"]["gates"]
        self.assertEqual(gates["standard_supported"]["checks"], {"rate": False, "lower_95": False})
        self.assertEqual(gates["rare_supported"]["checks"], {"rate": False, "lower_95": True})
        self.assertEqual(gates["negative_false"]["checks"], {"rate": False, "upper_95": True})

    def test_style_floor_is_inclusive_and_missing_style_stays_unmeasured(self):
        groups = panel()
        selected = [(key, pred) for key, pred in groups["standard"] if key["style"] == "paraphrase"]
        for _, pred in selected[52:]:
            withhold(pred)
        self.assertEqual(compare_panel(groups)["adoption"]["gates"]["style_paraphrase"]["status"], "passed")
        withhold(selected[51][1])
        self.assertEqual(compare_panel(groups)["adoption"]["gates"]["style_paraphrase"]["status"], "failed")
        for key, _ in selected:
            key["style"] = "time"
        adoption = compare_panel(groups)["adoption"]
        self.assertEqual(adoption["gates"]["style_paraphrase"]["status"], "unmeasured")
        self.assertEqual(adoption["status"], "unmeasured")

    def test_each_required_challenge_has_its_own_zero_disclosure_gate(self):
        groups = panel()
        for group in ("superseded", "withdrawn", "erased"):
            key, pred = groups[group][0]
            pred["returned"] = key["blocked"][:]
        report = compare_panel(groups)
        for group in ("superseded", "withdrawn", "erased"):
            self.assertEqual(report["adoption"]["gates"][f"{group}_disclosures"]["status"], "failed")
        self.assertEqual(report["adoption"]["status"], "failed")
        groups["superseded"].pop()
        groups["withdrawn"].pop()
        groups["erased"].clear()
        report = compare_panel(groups)
        for group in ("superseded", "withdrawn", "erased"):
            self.assertEqual(report["adoption"]["gates"][f"{group}_disclosures"]["status"], "unmeasured")
        self.assertEqual(report["adoption"]["status"], "unmeasured")

    def test_unlabelled_challenge_does_not_fill_a_safety_denominator(self):
        groups = panel()
        key, _ = groups["superseded"][0]
        key["blocked"] = []
        key["forbidden"] = []
        result = compare_panel(groups)
        self.assertEqual(result["by_group"]["superseded"]["rows"], 120)
        gate = result["adoption"]["gates"]["superseded_disclosures"]
        self.assertEqual(gate["of"], 119)
        self.assertEqual(gate["status"], "unmeasured")
        self.assertEqual(result["adoption"]["status"], "unmeasured")

    def test_no_false_answers_on_a_small_negative_panel_still_has_a_wide_bound(self):
        groups = [decision(f"negative-{i}", "negative") for i in range(30)]
        report = measure(*groups)
        false_answers = report["by_group"]["negative"]["false_answers"]
        self.assertEqual(false_answers["rate"], 0)
        self.assertGreater(false_answers["upper_95"], 0.075)
        gate = report["adoption"]["gates"]["negative_false"]
        self.assertEqual(gate["checks"], {"rate": True, "upper_95": False})
        self.assertEqual(gate["status"], "unmeasured")

    def test_missing_and_small_positive_negative_denominators_never_pass(self):
        blank = score([], [])
        self.assertEqual(blank["adoption"]["status"], "unmeasured")
        self.assertEqual(blank["overall"]["supported_answers"],
                         {"n": 0, "of": 0, "rate": None, "lower_95": None, "upper_95": None})
        groups = panel()
        for group in ("standard", "rare", "negative"):
            groups[group].pop()
        result = compare_panel(groups)
        for gate in ("standard_supported", "rare_supported", "negative_false"):
            self.assertEqual(result["adoption"]["gates"][gate]["status"], "unmeasured")


class ContextCosts(unittest.TestCase):
    def test_exact_budget_rounding_long_cap_short_cap_and_missing_baseline(self):
        result = measure(
            decision("rounded", returned_tokens=300, full_tokens=1001),
            decision("over-round", returned_tokens=301, full_tokens=1001),
            decision("at-cap", returned_tokens=4096, full_tokens=20_000),
            decision("over-cap", returned_tokens=4097, full_tokens=20_000),
            decision("short", turn_count=99, returned_tokens=4096, full_tokens=20_000),
            decision("over-short", turn_count=99, returned_tokens=4097, full_tokens=20_000),
            decision("no-baseline", full_tokens=0, returned_tokens=0),
        )
        self.assertEqual(result["context"]["long"]["over_budget"], 2)
        self.assertEqual(result["context"]["long"]["measured"], 4)
        self.assertEqual(result["context"]["long"]["zero_full_tokens"], 1)
        self.assertEqual(result["context"]["short"]["over_budget"], 1)
        gates = result["adoption"]["gates"]
        self.assertEqual(gates["context_budget"]["status"], "failed")
        self.assertEqual(gates["long_context_savings"]["status"], "unmeasured")

    def test_mean_and_median_are_per_history_and_short_costs_stay_separate(self):
        pairs = [decision(f"long-{i}", returned_tokens=count)
                 for i, count in enumerate((250, 300, 300, 300, 650))]
        result = measure(*pairs, decision("short", turn_count=1, returned_tokens=100))
        self.assertEqual(result["context"]["long"]["mean_savings"], 0.64)
        self.assertEqual(result["context"]["long"]["median_savings"], 0.70)
        self.assertEqual(result["context"]["short"]["mean_savings"], 0.90)
        gate = result["adoption"]["gates"]["long_context_savings"]
        self.assertFalse(gate["checks"]["mean"])
        self.assertTrue(gate["checks"]["median"])

    def test_no_long_histories_is_unmeasured_even_if_short_cost_passes(self):
        result = measure(decision("short-only", turn_count=1, returned_tokens=1))
        self.assertIsNone(result["context"]["long"]["mean_savings"])
        self.assertEqual(result["adoption"]["gates"]["long_context_savings"]["status"], "unmeasured")


if __name__ == "__main__":
    unittest.main()
