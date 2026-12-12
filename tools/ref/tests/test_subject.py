"""Tests for the subject walk classifier (docs/contracts/subject-walk.md)."""

import unittest

from ref import reason, subject
from ref import ROOT as REPO_ROOT


TURN = "sha256:" + "1" * 64


def compile_(text):
    return reason.compile_set(reason.parse_toml(text))


def assertion(predicate, conflict=None, evidence=()):
    return subject.Assertion(
        subject=TURN,
        predicate=predicate,
        args=(TURN,),
        context="test",
        conflict=conflict,
        evidence=evidence,
    )


class Statuses(unittest.TestCase):
    """Each of the seven statuses from the contract's first-matching order."""

    def test_strictly_established_from_fixed_rule_over_checked_fact(self):
        cs = compile_("""
id = "pneuma-rules-subject-strict/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "p", args = ["record"], origin = "derived" },
]
rule = [
  { id = "r1", kind = "fixed", head = ["p", "?t"], body = [["a", "?t"]] },
]
""")
        run_ = subject.run(cs, [["a", TURN]])
        self.assertEqual(subject.classify(run_, assertion("p"), rule_id="r1"), "strictly-established")

    def test_defeasibly_warranted_from_default_rule_over_checked_fact(self):
        cs = compile_("""
id = "pneuma-rules-subject-warranted/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "p", args = ["record"], origin = "derived" },
]
rule = [
  { id = "r1", kind = "default", head = ["p", "?t"], body = [["a", "?t"]] },
]
""")
        run_ = subject.run(cs, [["a", TURN]])
        self.assertEqual(subject.classify(run_, assertion("p"), rule_id="r1"), "defeasibly-warranted")

    def test_refuted_when_blocked_by_a_fixed_rival(self):
        cs = compile_("""
id = "pneuma-rules-subject-blocked/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "b", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
  { name = "y", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rx", kind = "default", head = ["x", "?t"], body = [["a", "?t"]] },
  { id = "ry", kind = "fixed", head = ["y", "?t"], body = [["b", "?t"]] },
]
conflict = [
  { id = "xy", a = "x", b = "y", key_a = [0], key_b = [0] },
]
""")
        run_ = subject.run(cs, [["a", TURN], ["b", TURN]])
        self.assertEqual(
            subject.classify(run_, assertion("x", conflict="xy"), rule_id="rx"),
            "refuted",
        )

    def test_refuted_when_outranked_by_a_held_rival(self):
        cs = compile_("""
id = "pneuma-rules-subject-outranked/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "b", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
  { name = "y", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rx", kind = "default", head = ["x", "?t"], body = [["a", "?t"]] },
  { id = "ry", kind = "default", head = ["y", "?t"], body = [["b", "?t"]] },
]
conflict = [
  { id = "xy", a = "x", b = "y", key_a = [0], key_b = [0] },
]
outranks = [
  { higher = "ry", lower = "rx" },
]
""")
        run_ = subject.run(cs, [["a", TURN], ["b", TURN]])
        self.assertEqual(
            subject.classify(run_, assertion("x", conflict="xy"), rule_id="rx"),
            "refuted",
        )

    def test_unresolved_when_conflict_is_undecided(self):
        cs = compile_("""
id = "pneuma-rules-subject-undecided/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "b", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
  { name = "y", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rx", kind = "default", head = ["x", "?t"], body = [["a", "?t"]] },
  { id = "ry", kind = "default", head = ["y", "?t"], body = [["b", "?t"]] },
]
conflict = [
  { id = "xy", a = "x", b = "y", key_a = [0], key_b = [0], may_be_undecided = true },
]
""")
        run_ = subject.run(cs, [["a", TURN], ["b", TURN]])
        self.assertEqual(
            subject.classify(run_, assertion("x", conflict="xy"), rule_id="rx"),
            "unresolved",
        )

    def test_defeated_when_overturned_with_no_held_opposite(self):
        cs = compile_("""
id = "pneuma-rules-subject-defeated/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "b", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rx", kind = "default", head = ["x", "?t"], body = [["a", "?t"]] },
]
overturn = [
  { id = "o1", targets = ["rx"], body = [["b", "?t"]] },
]
""")
        run_ = subject.run(cs, [["a", TURN], ["b", TURN]])
        self.assertEqual(subject.classify(run_, assertion("x"), rule_id="rx"), "defeated")

    def test_unknown_when_no_applicable_candidate(self):
        cs = compile_("""
id = "pneuma-rules-subject-unknown/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rx", kind = "default", head = ["x", "?t"], body = [["a", "?t"]] },
]
""")
        run_ = subject.run(cs, [])
        self.assertEqual(subject.classify(run_, assertion("x"), rule_id="rx"), "unknown")

    def test_not_applicable_only_from_scope_or_schema(self):
        cs = compile_("""
id = "pneuma-rules-subject-na/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rx", kind = "default", head = ["x", "?t"], body = [["a", "?t"]] },
]
""")
        run_ = subject.run(cs, [["a", TURN]])
        self.assertEqual(
            subject.classify(run_, assertion("x"), applicable=False, rule_id="rx"),
            "not-applicable",
        )


class WalkErrors(unittest.TestCase):
    def test_fixed_conflict_fails_the_walk_with_no_status(self):
        cs = compile_("""
id = "pneuma-rules-subject-conflict/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "b", args = ["record"], origin = "checked" },
  { name = "x", args = ["record"], origin = "derived" },
  { name = "y", args = ["record"], origin = "derived" },
]
rule = [
  { id = "r1", kind = "fixed", head = ["x", "?t"], body = [["a", "?t"]] },
  { id = "r2", kind = "fixed", head = ["y", "?t"], body = [["b", "?t"]] },
]
conflict = [
  { id = "xy", a = "x", b = "y", key_a = [0], key_b = [0] },
]
""")
        with self.assertRaises(subject.WalkError) as caught:
            subject.run(cs, [["a", TURN], ["b", TURN]])
        self.assertEqual(caught.exception.detail["code"], "fixed-conflict")


class Spike(unittest.TestCase):
    """The synthetic subject walk still classifies its three snapshots."""

    def test_timeout_case(self):
        import spike_subject_walk as spike
        text = (REPO_ROOT / "spikes" / "subject-walk.toml").read_text(encoding="utf-8")
        compiled = reason.compile_set(reason.parse_toml(text))
        description = spike.evaluate(compiled, spike.DESCRIBE, "10")
        before = spike.evaluate(compiled, spike.CHANGE, "10")
        after = spike.evaluate(compiled, spike.CHANGE, "11")
        self.assertEqual(description["claims"]["3"]["status"], "strictly-established")
        self.assertEqual(before["claims"]["5"]["status"], "defeasibly-warranted")
        self.assertEqual(before["claims"]["6"]["status"], "defeasibly-warranted")
        self.assertEqual(before["claims"]["7"]["status"], "unknown")
        self.assertEqual(after["claims"]["5"]["status"], "defeated")
        self.assertEqual(after["claims"]["6"]["status"], "unknown")
        self.assertEqual(after["claims"]["3"], description["claims"]["3"])


if __name__ == "__main__":
    unittest.main()
