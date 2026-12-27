"""Synthetic controls for nested passes and conditional release."""

import json
import unittest
from dataclasses import replace
from unittest.mock import patch

import lens_rules


_FOUNDATION = ["0", "O", "X", "1", "2", "O", "X", "3"]
_TRANSITION = ["4", "O", "X", "5", "6", "O", "X", "7"]


def level(key, **flags):
    return {
        "key": key,
        "source": True,
        "identity": True,
        "relation": True,
        "doubt": False,
        "replacement": False,
        "observed": False,
        **flags,
    }


def gap(walk, index, rule):
    match, = [item for item in walk["passes"][index]["O"]["gaps"] if item["rule"] == rule]
    return match["missing"]


class NestedPasses(unittest.TestCase):
    def test_complete_path_derives_both_foundational_passes_at_each_level(self):
        result = lens_rules.evaluate([level("region"), level("desk"), level("badge")])
        self.assertEqual(set(result), {"allowed", "traces"})
        self.assertIs(result["allowed"], True)
        self.assertEqual(len(result["traces"]), 3)
        for ordinal, walk in enumerate(result["traces"], 1):
            with self.subTest(ordinal=ordinal):
                subject = str(ordinal)
                self.assertEqual(walk["steps"], _FOUNDATION)
                origin, relation = walk["passes"]
                self.assertEqual((origin["from"], origin["to"]), ("0", "1"))
                self.assertEqual((relation["from"], relation["to"]), ("2", "3"))
                self.assertEqual(origin["O"]["checked"], [["identity", subject], ["source", subject]])
                self.assertEqual(origin["O"]["held"][0]["head"], ["distinguished", subject])
                self.assertEqual(origin["X"], {"outcome": "no-applicable-adaptation"})
                self.assertEqual(relation["O"]["checked"], [["relation", subject]])
                self.assertEqual(relation["O"]["held"][0]["head"], ["related", subject])
                default, = relation["X"]["defaults"]
                self.assertEqual(default["head"], ["usable", subject])
                self.assertEqual(default["fate"], "held")
                self.assertEqual(default["status"], "defeasibly-warranted")

    def test_any_missing_child_check_blocks_release(self):
        for flag in ("source", "identity", "relation"):
            with self.subTest(flag=flag):
                result = lens_rules.evaluate([level("region"), level("badge", **{flag: False})])
                self.assertIs(result["allowed"], False)
                parent, child = result["traces"]
                self.assertEqual(parent["passes"][1]["X"]["defaults"][0]["fate"], "held")
                index, rule = (1, "relate") if flag == "relation" else (0, "distinguish")
                self.assertEqual(gap(child, index, rule), [[flag, "2"]])
                self.assertEqual(child["passes"][1]["X"], {"outcome": "no-applicable-adaptation"})

    def test_missing_ancestor_cannot_be_reconstructed_by_a_complete_descendant(self):
        for missing in (0, 1):
            with self.subTest(missing=missing):
                levels = [level("region"), level("desk"), level("badge")]
                levels[missing]["source"] = False
                result = lens_rules.evaluate(levels)
                self.assertIs(result["allowed"], False)
                self.assertEqual(len(result["traces"]), 3)
                for depth in range(missing + 1, 3):
                    trace = result["traces"][depth]
                    self.assertEqual(gap(trace, 0, "distinguish"), [["parent-usable", str(depth + 1)]])
                    self.assertEqual(trace["steps"], _FOUNDATION)

    def test_checked_doubt_overturns_the_default_instead_of_removing_checked_support(self):
        result = lens_rules.evaluate([level("region", doubt=True), level("badge")])
        self.assertIs(result["allowed"], False)
        parent, child = result["traces"]
        relation = parent["passes"][1]
        self.assertIn(["doubt", "1"], relation["O"]["checked"])
        self.assertEqual(relation["O"]["held"][0]["head"], ["related", "1"])
        self.assertEqual(relation["O"]["gaps"], [])
        default, = relation["X"]["defaults"]
        self.assertEqual(default["fate"], "overturned")
        self.assertEqual(default["overturned_by"], ["deny-use-on-doubt"])
        self.assertEqual(default["status"], "defeated")
        self.assertEqual(gap(child, 0, "distinguish"), [["parent-usable", "2"]])

    def test_transition_runs_at_leaf_and_needs_replacement_and_observation_there(self):
        root = level("scope", replacement=True, observed=True)
        for replacement, observed, allowed in (
            (False, False, False), (False, True, False),
            (True, False, False), (True, True, True),
        ):
            with self.subTest(replacement=replacement, observed=observed):
                leaf = level("assertion", replacement=replacement, observed=observed)
                result = lens_rules.evaluate([root, leaf], transition=True)
                self.assertIs(result["allowed"], allowed)
                root_walk, leaf_walk = result["traces"]
                self.assertEqual(root_walk["steps"], _FOUNDATION)
                self.assertEqual(leaf_walk["steps"], _FOUNDATION + _TRANSITION)
                regulation, operation = leaf_walk["passes"][2:]
                self.assertEqual(regulation["O"]["checked"], [["replacement", "2"]] if replacement else [])
                self.assertEqual(operation["O"]["checked"], [["observed", "2"]] if observed else [])
                if not replacement:
                    self.assertEqual(gap(leaf_walk, 2, "regulate-replacement"), [["replacement", "2"]])
                elif not observed:
                    self.assertEqual(gap(leaf_walk, 3, "verify-operation"), [["observed", "2"]])
                else:
                    self.assertEqual(operation["O"]["held"][0]["head"], ["operation-verified", "2"])

    def test_transition_cannot_resolve_opposing_evidence_or_a_missing_parent(self):
        leaf = level("assertion", replacement=True, observed=True)
        opposed = lens_rules.evaluate([level("scope"), dict(leaf, doubt=True)], transition=True)
        self.assertIs(opposed["allowed"], False)
        leaf_walk = opposed["traces"][-1]
        self.assertEqual(leaf_walk["passes"][1]["X"]["defaults"][0]["status"], "defeated")
        self.assertEqual(gap(leaf_walk, 2, "regulate-replacement"), [["usable", "2"]])
        self.assertEqual(gap(leaf_walk, 3, "verify-operation"), [["regulated", "2"]])

        missing = lens_rules.evaluate([level("scope", identity=False), leaf], transition=True)
        self.assertIs(missing["allowed"], False)
        leaf_walk = missing["traces"][-1]
        self.assertEqual(gap(leaf_walk, 0, "distinguish"), [["parent-usable", "2"]])
        self.assertEqual(gap(leaf_walk, 2, "regulate-replacement"), [["usable", "2"]])

    def test_replay_is_identical_and_changed_evidence_recomputes(self):
        levels = [level("scope"), level("badge", replacement=True, observed=True)]
        original = lens_rules.evaluate(levels, transition=True)
        saved = json.dumps(original, sort_keys=True)
        copied_levels = json.loads(json.dumps(levels))
        self.assertEqual(json.dumps(lens_rules.evaluate(copied_levels, transition=True), sort_keys=True), saved)
        original["traces"][-1]["passes"].clear()
        self.assertEqual(json.dumps(lens_rules.evaluate(levels, transition=True), sort_keys=True), saved)
        levels[1]["observed"] = False
        self.assertIs(lens_rules.evaluate(levels, transition=True)["allowed"], False)
        self.assertEqual(lens_rules.evaluate(levels), lens_rules.evaluate(copied_levels))
        self.assertEqual(json.dumps(lens_rules.evaluate(copied_levels, transition=True), sort_keys=True), saved)

    def test_one_and_eight_levels_are_supported_and_nine_are_rejected(self):
        levels = [level(f"part-{i}", replacement=True, observed=True) for i in range(1, 10)]
        for depth in (1, 8):
            with self.subTest(depth=depth):
                result = lens_rules.evaluate(levels[:depth], transition=True)
                self.assertIs(result["allowed"], True)
                self.assertEqual(len(result["traces"]), depth)
                self.assertEqual(result["traces"][-1]["steps"], _FOUNDATION + _TRANSITION)
        with self.assertRaises(ValueError):
            lens_rules.evaluate(levels)

    def test_malformed_input_is_rejected_before_running_the_engine(self):
        missing = level("root")
        del missing["observed"]
        for levels, transition in (
            ([], False),
            ((level("root"),), False),
            ([None], False),
            ([level("")], False),
            ([level(4)], False),
            ([level("root"), level("root")], False),
            ([level("root", source=1)], False),
            ([level("root", doubt=None)], False),
            ([level("root", extra=True)], False),
            ([level("root"), missing], False),
            ([level("root")], "transition"),
        ):
            with self.subTest(levels=levels, transition=transition):
                with patch.object(lens_rules.reason, "run") as run:
                    with self.assertRaises(ValueError):
                        lens_rules.evaluate(levels, transition=transition)
                    run.assert_not_called()

    def test_opaque_keys_are_absent_from_a_withheld_trace(self):
        levels = [level("Cèdre East"), level("Gate Ω", relation=False)]
        result = lens_rules.evaluate(levels)
        self.assertIs(result["allowed"], False)
        text = json.dumps(result, ensure_ascii=False)
        self.assertNotIn(levels[0]["key"], text)
        self.assertNotIn(levels[1]["key"], text)
        self.assertEqual(gap(result["traces"][-1], 1, "relate"), [["relation", "2"]])

    def test_the_checked_pass_map_refuses_a_read_from_a_later_pass(self):
        compiled, pass_map = lens_rules._checked_rules(False)
        origin, relation, regulation, operation = pass_map.passes
        bad_map = replace(pass_map, passes=(
            replace(origin, rules=(*origin.rules, "allow-use"), overturns=relation.overturns),
            replace(relation, rules=("relate",), overturns=()),
            regulation,
            operation,
        ))
        with patch.object(lens_rules, "_checked_rules", return_value=(compiled, bad_map)):
            with self.assertRaisesRegex(ValueError, "later-read"):
                lens_rules.evaluate([level("scope")])
