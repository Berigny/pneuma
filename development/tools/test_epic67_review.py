"""Readiness and defeat on the actual independent comparison plan."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    import plan_walk
finally:
    sys.path.pop(0)


PLAN, = (Path(__file__).resolve().parents[1] / "epics").glob("epic-67-*/*.spl")
BUILD = {"completed-" + task for task in (
    "baselines", "turns", "authority", "proposals", "support", "score", "replay")}
REVIEW = {"completed-comparison", "completed-finalise", "contract-rules-hold",
          "review-evidence-recorded", "claim-67-01-reviewed"}
RETEST = "claim-67-01-remediation-verified"
FAILURE = "comparison-invalid"
CLOSURE = "epic-67-closure-ready"


def evaluate(extra):
    facts, rules, prefers = plan_walk.read(PLAN)
    facts = (facts - BUILD - REVIEW - {RETEST, FAILURE}) | extra
    text, clash = plan_walk.rule_set("review", facts, rules, prefers)
    compiled = plan_walk.reason.compile_set(plan_walk.reason.parse_toml(text))
    result = plan_walk.reason.run(compiled, [(f,) for f in sorted(facts - clash)])
    return {a[0] for a in result.held()} | facts


class Review(unittest.TestCase):
    def test_no_sealed_comparison_until_all_seven_builds(self):
        initial = evaluate(set())
        self.assertIn("ready-comparison", evaluate(BUILD))
        self.assertNotIn("ready-finalise", evaluate(BUILD))
        self.assertIn("ready-finalise", evaluate(BUILD | {"completed-comparison"}))
        for completed in BUILD:
            with self.subTest(missing=completed):
                self.assertIn(completed.replace("completed-", "ready-"), initial)
                missing = BUILD - {completed}
                self.assertNotIn("ready-comparison", evaluate(missing))
                self.assertNotIn("ready-finalise", evaluate(missing | REVIEW))
                self.assertNotIn(CLOSURE, evaluate(missing | REVIEW))

    def test_no_handoff_without_review_and_retest_after_failure(self):
        self.assertIn(CLOSURE, evaluate(BUILD | REVIEW))
        for fact in REVIEW:
            self.assertNotIn(CLOSURE, evaluate(BUILD | (REVIEW - {fact})))
        failed = BUILD | REVIEW | {FAILURE}
        self.assertNotIn(CLOSURE, evaluate(failed))
        self.assertNotIn(CLOSURE, evaluate((failed | {RETEST}) - {"claim-67-01-reviewed"}))
        self.assertIn(CLOSURE, evaluate(failed | {RETEST}))
