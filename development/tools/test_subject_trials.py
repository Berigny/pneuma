"""Readiness and defeat on both subject trial plans."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    import plan_walk
finally:
    sys.path.pop(0)


def evaluate(number, extra):
    path, = (Path(__file__).resolve().parents[1] / "epics").glob(f"epic-{number}-*/*.spl")
    facts, rules, prefers = plan_walk.read(path)
    facts = {name for name in facts if name.startswith(("agent-", "task-", "no-deps-"))} | extra
    text, clash = plan_walk.rule_set("review", facts, rules, prefers)
    compiled = plan_walk.reason.compile_set(plan_walk.reason.parse_toml(text))
    result = plan_walk.reason.run(compiled, [(f,) for f in sorted(facts - clash)])
    return {a[0] for a in result.held()} | facts


class SubjectTrials(unittest.TestCase):
    def check_plan(self, number, tasks, failure):
        build = {"completed-" + task for task in tasks}
        review = {"completed-finalise", "contract-rules-hold", "review-evidence-recorded",
                  f"claim-{number}-01-reviewed"}
        closure = f"epic-{number}-closure-ready"
        retest = f"claim-{number}-01-remediation-verified"
        start = evaluate(number, set())
        self.assertNotIn("ready-" + tasks[-1], start)
        self.assertIn("ready-" + tasks[-1], evaluate(number, {"completed-" + tasks[-2]}))
        for task in tasks:
            if task != tasks[-1]:
                self.assertIn("ready-" + task, start)
            self.assertNotIn("ready-finalise", evaluate(number, build - {"completed-" + task}))
        self.assertIn("ready-finalise", evaluate(number, build))
        all_facts = build | review
        self.assertIn(closure, evaluate(number, all_facts))
        for missing in all_facts:
            self.assertNotIn(closure, evaluate(number, all_facts - {missing}))
        failed = all_facts | {failure}
        self.assertNotIn(closure, evaluate(number, failed))
        self.assertIn(closure, evaluate(number, failed | {retest}))

    def test_interpretation_needs_all_controls_and_retest_after_invalid_walk(self):
        self.check_plan(68, ("passes", "interpret", "directory", "panel", "measure", "scope"), "walk-invalid")

    def test_disclosure_review_needs_all_controls_and_retest_after_invalid_continuity(self):
        self.check_plan(69, ("boundaries", "changes", "probe", "citations"), "continuity-invalid")
