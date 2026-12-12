"""Tests for plan_walk: SPL plans on pneuma's engine, and ticket records.

Run from the repository root:
    python3 -I -m unittest discover -s development/tools -p 'test_*.py'
No test calls Hence; agreement with Hence is checked by running plan_walk.
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import plan_walk  # noqa: E402

PLAN = """
(meta plan (id "X") (title "X") (description "X"))
(given agent-engineer-available)
(given task-a)
(given task-b)
(given no-deps-a)
(meta task-a (description "E99-T01 First"))
(meta task-b (description "E99-T02 Second"))
(normally r-ready-a (and task-a no-deps-a) ready-a)
(normally r-ready-b (and task-b completed-a) ready-b)
(normally r-assign-a (and ready-a agent-engineer-available) assign-to-a-engineer)
(normally r-pending-done agent-engineer-available (not done))
(normally r-done completed-b done)
(normally r-block (and task-b blocker) (not ready-b))
(normally r-hold-blocker agent-engineer-available blocker)
(prefer r-ready-b r-block)
(claims agent:engineer (given completed-a))
"""


def held_of(text):
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "plan.spl"
        p.write_text(text)
        held, meta = plan_walk.pneuma_conclusions(p)
        return held, meta


class Plans(unittest.TestCase):
    def test_defaults_chain_and_claims_count_as_given(self):
        held, meta = held_of(PLAN)
        self.assertIn("completed-a", held)
        self.assertIn("ready-a", held)
        self.assertIn("ready-b", held)
        self.assertEqual(meta["task-a"], "E99-T01 First")

    def test_a_pending_default_needs_no_counterpart(self):
        held, _ = held_of(PLAN)
        self.assertNotIn("done", held)

    def test_an_outranked_negative_rule_overturns_nothing(self):
        held, _ = held_of(PLAN)
        self.assertIn("blocker", held)
        self.assertIn("ready-b", held)

    def test_an_unranked_negative_rule_overturns(self):
        held, _ = held_of(PLAN.replace("(prefer r-ready-b r-block)", ""))
        self.assertNotIn("ready-b", held)

    def test_long_labels_get_a_stable_short_id(self):
        long = "r-" + "x" * 80
        self.assertEqual(plan_walk.short(long), plan_walk.short(long))
        self.assertLessEqual(len(plan_walk.short(long)), plan_walk.MAX_NAME)
        self.assertEqual(plan_walk.short("r-ready-a"), "r-ready-a")

    def test_untranslatable_forms_are_refused(self):
        with self.assertRaises(plan_walk.Untranslatable):
            held_of(PLAN + '(import "other.spl")')
        with self.assertRaises(plan_walk.Untranslatable):
            held_of(PLAN + "(normally r-neg (and task-a (not task-b)) z)")


def record(claims, path=None):
    return {"trace": plan_walk.TRACE, "subject": "task:a", "context": "epic-99", "goal": "g",
            "path": path or plan_walk.FOUNDATIONAL, "claim": claims}


class Records(unittest.TestCase):
    def setUp(self):
        self.repo_file = "development/tools/plan_walk.py"
        self.digest = plan_walk.sha256_file(self.repo_file)

    def status(self, claims, plan_held=frozenset({"completed-a"})):
        return plan_walk.walk_ticket("a", record(claims), set(plan_held))

    def test_pinned_and_unchanged_is_defeasibly_warranted(self):
        overall, _ = self.status([{"id": "c", "says": "s",
                                   "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}])
        self.assertEqual(overall, "defeasibly-warranted")

    def test_a_changed_artifact_defeats_the_claim(self):
        overall, status = self.status([{"id": "c", "says": "s",
                                         "artifacts": [{"path": self.repo_file, "sha256": "0" * 64}]}])
        self.assertEqual(overall, "defeated")
        self.assertEqual(status["c"], ("defeated", ["artifact-changed"]))

    def test_a_missing_artifact_defeats_the_claim(self):
        _, status = self.status([{"id": "c", "says": "s",
                                  "artifacts": [{"path": "no/such/file", "sha256": "0" * 64}]}])
        self.assertEqual(status["c"], ("defeated", ["artifact-missing"]))

    def test_a_dispute_defeats_the_claim(self):
        _, status = self.status([{"id": "c", "says": "s", "disputed": "reviewer: criterion not met",
                                  "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}])
        self.assertEqual(status["c"], ("defeated", ["claim-disputed"]))

    def test_an_upstream_block_defeats_every_claim(self):
        overall, _ = self.status([{"id": "c", "says": "s",
                                   "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}],
                                 {"completed-a", "upstream-blocked-a"})
        self.assertEqual(overall, "defeated")

    def test_unpinned_support_is_unknown(self):
        overall, _ = self.status([{"id": "c", "says": "s", "artifacts": [{"path": self.repo_file}]}])
        self.assertEqual(overall, "unknown")

    def test_not_ready_is_unknown(self):
        overall, _ = self.status([{"id": "c", "says": "s",
                                   "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}],
                                 frozenset())
        self.assertEqual(overall, "unknown")

    def test_a_local_check_never_establishes(self):
        overall, _ = self.status([{"id": "c", "says": "s",
                                   "artifacts": [{"path": self.repo_file, "sha256": self.digest}],
                                   "checks": [{"command": "true", "by": "local"}]}])
        self.assertEqual(overall, "defeasibly-warranted")

    def test_the_ticket_takes_its_weakest_claim(self):
        good = {"id": "c", "says": "s", "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}
        bad = {"id": "d", "says": "s", "artifacts": [{"path": self.repo_file, "sha256": "0" * 64}]}
        self.assertEqual(self.status([good, bad])[0], "defeated")

    def test_validation(self):
        self.assertEqual(plan_walk.validate(record([{"id": "c", "says": "s"}]), "a"), [])
        self.assertTrue(plan_walk.validate(record([{"id": "c", "says": "s"}]), "b"))
        self.assertTrue(plan_walk.validate(record([{"id": "c", "says": "s"}], ["0", "1"]), "a"))
        self.assertTrue(plan_walk.validate(record([]), "a"))
        self.assertTrue(plan_walk.validate(record([{"id": "c", "says": "s",
                                                    "checks": [{"command": "x", "by": "ci"}]}]), "a"))
        self.assertTrue(plan_walk.validate(record([{"id": "C", "says": "s"}]), "a"))


if __name__ == "__main__":
    unittest.main()
