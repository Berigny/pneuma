"""Exercise the review conditions on the actual Epic 63 plan, without editing it."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    import plan_walk
finally:
    sys.path.pop(0)


PLAN, = (Path(__file__).resolve().parents[1] / "epics").glob("epic-63-*/*.spl")
CLOSURE = "epic-63-closure-ready"
REVIEW = {"completed-finalise", "contract-rules-hold", "review-evidence-recorded",
          "claim-63-01-reviewed"}
FAILURE = "comparison-invalid"
RETEST = "claim-63-01-remediation-verified"


def evaluate(extra, omit=()):
    facts, rules, prefers = plan_walk.read(PLAN)
    # Vary only the review inputs, even after the real review is recorded.
    facts = (facts - REVIEW - {FAILURE, RETEST} | extra) - set(omit)
    text, clash = plan_walk.rule_set("review", facts, rules, prefers)
    compiled = plan_walk.reason.compile_set(plan_walk.reason.parse_toml(text))
    result = plan_walk.reason.run(compiled, [(f,) for f in sorted(facts - clash)])
    return {a[0] for a in result.held()} | facts


class Review(unittest.TestCase):
    def test_all_three_retrieval_trials_and_each_review_fact_are_required(self):
        self.assertIn("ready-finalise", evaluate(set()))
        self.assertIn(CLOSURE, evaluate(REVIEW))
        for fact in REVIEW:
            with self.subTest(missing=fact):
                self.assertNotIn(CLOSURE, evaluate(REVIEW - {fact}))
        tasks = {f for f in plan_walk.read(PLAN)[0] if f.startswith("task-")} - {"task-finalise"}
        self.assertEqual(len(tasks), 3)
        for name in tasks:
            with self.subTest(missing=name):
                result = evaluate(REVIEW, ["completed-" + name.removeprefix("task-")])
                self.assertNotIn("ready-finalise", result)
                self.assertNotIn(CLOSURE, result)

    def test_a_failed_retrieval_comparison_blocks_handoff_until_retested_and_reviewed(self):
        failed = REVIEW | {FAILURE}
        self.assertNotIn(CLOSURE, evaluate(failed))
        self.assertNotIn("claim-63-01-cleared", evaluate(failed))
        self.assertNotIn(CLOSURE, evaluate(failed | {RETEST}, ["claim-63-01-reviewed"]))
        self.assertIn(CLOSURE, evaluate(failed | {RETEST}))
