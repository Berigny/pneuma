"""Tests for plan_walk: SPL plans on pneuma's engine, and ticket records.

Run from the repository root:
    python3 -I -m unittest discover -s development/tools -p 'test_*.py'
No test calls Hence; agreement with Hence is checked by running plan_walk.
"""

import subprocess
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
        self.assertEqual(status["c"][:2], ("defeated", ["artifact-changed", self.repo_file]))

    def test_a_missing_artifact_defeats_the_claim(self):
        _, status = self.status([{"id": "c", "says": "s",
                                  "artifacts": [{"path": "no/such/file", "sha256": "0" * 64}]}])
        self.assertEqual(status["c"][:2], ("defeated", ["artifact-missing", "no/such/file"]))

    def test_a_dispute_defeats_the_claim(self):
        _, status = self.status([{"id": "c", "says": "s", "disputed": "reviewer: criterion not met",
                                  "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}])
        self.assertEqual(status["c"][:2], ("defeated", ["claim-disputed"]))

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


DOC = """# Title

## Alpha

alpha text

```sh
# not a heading
```

### Alpha detail

more

## Beta

beta text
"""

WORKFLOW = """name: ci
on: push
jobs:
  rust:
    name: fmt, clippy and tests
    runs-on: ubuntu-latest
  vectors:
    runs-on: ubuntu-latest
"""


class Snapshots(unittest.TestCase):
    """Commit and section pins and captured runs, in a throwaway repository."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.saved = plan_walk.ROOT
        plan_walk.ROOT = self.root
        g = lambda *a: subprocess.run(["git", "-C", str(self.root), *a], check=True,  # noqa: E731
                                      capture_output=True)
        g("init", "-q")
        g("config", "user.email", "test@example.invalid")
        g("config", "user.name", "test")
        (self.root / ".github/workflows").mkdir(parents=True)
        (self.root / ".github/workflows/ci.yml").write_text(WORKFLOW)
        (self.root / "doc.md").write_text(DOC)
        g("add", "-A")
        g("commit", "-q", "-m", "first")
        self.first = g("rev-parse", "HEAD").stdout.decode().strip()
        (self.root / "doc.md").write_text(DOC.replace("beta text", "beta changed"))
        g("commit", "-qam", "second")
        self.second = g("rev-parse", "HEAD").stdout.decode().strip()

    def tearDown(self):
        plan_walk.ROOT = self.saved
        self.tmp.cleanup()

    def test_a_section_runs_to_the_next_heading_of_its_level(self):
        sec = plan_walk.section_of(DOC.encode(), "Alpha").decode()
        self.assertIn("# not a heading", sec)
        self.assertIn("### Alpha detail", sec)
        self.assertNotIn("Beta", sec)
        self.assertIsNone(plan_walk.section_of(DOC.encode(), "Gamma"))

    def test_a_section_pin_ignores_edits_elsewhere_in_its_file(self):
        alpha = {"path": "doc.md", "section": "Alpha"}
        beta = {"path": "doc.md", "section": "Beta"}
        self.assertEqual(plan_walk.artifact_hash(alpha, self.first), plan_walk.artifact_hash(alpha, self.second))
        self.assertNotEqual(plan_walk.artifact_hash(beta, self.first), plan_walk.artifact_hash(beta, self.second))
        self.assertNotEqual(plan_walk.artifact_hash({"path": "doc.md"}, self.first),
                            plan_walk.artifact_hash({"path": "doc.md"}, self.second))

    def snapshot(self, section, captured=()):
        art = {"path": "doc.md", "section": section}
        art["sha256"] = plan_walk.artifact_hash(art, self.first)
        return {"trace": plan_walk.TRACE, "subject": "task:a", "context": "x", "goal": "g",
                "path": plan_walk.FOUNDATIONAL, "commit": self.first,
                "claim": [{"id": "c", "says": "s", "artifacts": [art], "captured": list(captured)}]}

    def test_a_snapshot_holds_as_of_its_commit_and_reports_change_since(self):
        rec = self.snapshot("Beta")
        self.assertEqual(plan_walk.validate(rec, "a"), [])
        self.assertEqual(plan_walk.walk_ticket("a", rec, {"completed-a"}, self.first)[0], "defeasibly-warranted")
        now, status = plan_walk.walk_ticket("a", rec, {"completed-a"}, None)
        self.assertEqual(now, "defeated")
        self.assertEqual(status["c"][:2], ("defeated", ["artifact-changed", "doc.md \u00a7 Beta"]))
        self.assertEqual(plan_walk.walk_ticket("a", self.snapshot("Alpha"), {"completed-a"}, None)[0],
                         "defeasibly-warranted")

    def test_job_names_come_from_the_workflow_at_the_commit(self):
        self.assertEqual(plan_walk.job_names(self.first), {"rust": "fmt, clippy and tests", "vectors": "vectors"})

    def run_record(self, head=None, conclusion="success", name="fmt, clippy and tests",
                   path=".github/workflows/ci.yml"):
        return lambda run_id: {"head_sha": head or self.first, "path": path,
                               "jobs": [{"name": name, "conclusion": conclusion}]}

    def test_a_confirmed_capture_strictly_establishes(self):
        rec = self.snapshot("Alpha", [{"run": "7", "job": "rust"}])
        ok, notes, refused = plan_walk.captured_claims(rec, self.run_record())
        self.assertEqual((ok, notes, refused), ({"c"}, [], 0))
        self.assertEqual(plan_walk.walk_ticket("a", rec, {"completed-a"}, self.first, ok)[0],
                         "strictly-established")
        self.assertEqual(plan_walk.walk_ticket("a", rec, {"completed-a"}, None, ok)[0], "strictly-established")

    def test_a_capture_on_a_changed_artifact_establishes_only_the_snapshot(self):
        rec = self.snapshot("Beta", [{"run": "7", "job": "rust"}])
        ok, _, _ = plan_walk.captured_claims(rec, self.run_record())
        self.assertEqual(plan_walk.walk_ticket("a", rec, {"completed-a"}, self.first, ok)[0],
                         "strictly-established")
        self.assertEqual(plan_walk.walk_ticket("a", rec, {"completed-a"}, None, ok)[0], "defeated")

    def test_refused_captures_give_no_fact(self):
        cases = {
            "another commit": (self.run_record(head=self.second), "rust"),
            "failed job": (self.run_record(conclusion="failure"), "rust"),
            "unknown job": (self.run_record(), "nightly"),
            "no such job in the run": (self.run_record(name="other"), "rust"),
            "another workflow": (self.run_record(path=".github/workflows/mutants.yml"), "rust"),
        }
        for why, (fetch, job) in cases.items():
            with self.subTest(why):
                rec = self.snapshot("Alpha", [{"run": "7", "job": job}])
                ok, notes, refused = plan_walk.captured_claims(rec, fetch)
                self.assertEqual((ok, refused), (set(), 1))
                self.assertIn("refused", notes[0])

    def test_offline_verifies_nothing(self):
        rec = self.snapshot("Alpha", [{"run": "7", "job": "rust"}])
        ok, notes, refused = plan_walk.captured_claims(rec, None)
        self.assertEqual((ok, refused), (set(), 0))
        self.assertIn("offline", notes[0])

    def test_a_claim_named_refused_is_not_a_refusal(self):
        rec = self.snapshot("Alpha", [{"run": "7", "job": "rust"}])
        rec["claim"][0]["id"] = "inconsistent-refused"
        self.assertEqual(plan_walk.captured_claims(rec, None)[2], 0)

    def test_a_capture_needs_a_commit(self):
        rec = self.snapshot("Alpha", [{"run": "7", "job": "rust"}])
        del rec["commit"]
        self.assertTrue(plan_walk.validate(rec, "a"))

    def test_pin_at_a_commit_writes_the_commit_and_its_hashes(self):
        ticket = self.root / "t.md"
        ticket.write_text('x\n\n```record\ntrace = "ticket-walk/0"\npath = ["0"]\n'
                          'a = [{ path = "doc.md", section = "Beta" }]\n```\n')
        self.assertEqual(plan_walk.pin([ticket], self.first[:7]), 0)
        text = ticket.read_text()
        self.assertIn(f'commit = "{self.first}"', text)
        want = plan_walk.artifact_hash({"path": "doc.md", "section": "Beta"}, self.first)
        self.assertIn(f'{{ path = "doc.md", section = "Beta", sha256 = "{want}" }}', text)
        self.assertEqual(plan_walk.pin([ticket], self.second), 0)
        self.assertEqual(ticket.read_text().count("commit = "), 1)


FULL = {
    "valid": True, "plan_match": True, "pinned": True, "mismatch": False, "commit": True,
    "result_names_run": True, "rule_claims": ["rule-99-01"], "rule_sections": [("docs/design.md", "S")],
    "dependencies": ["completed-z"], "cites_decisions": True, "later_tickets": ["t2"],
    "ci_jobs": [("rule-99-01", "rust")], "merged": True, "completed": True, "handoff": True,
    "built_on": ["b"],
}


class Grades(unittest.TestCase):
    """A ticket's grade toward the full score, counted, never written."""

    def counts(self, inputs, without=None):
        return {k: len(v) for k, v in plan_walk.grade_items(inputs, without).items()}

    def test_removing_any_item_kind_changes_a_count(self):
        full = self.counts(FULL)
        for factor, kind in plan_walk.ITEM_KINDS:
            with self.subTest(kind=kind):
                self.assertEqual(self.counts(FULL, (factor, kind))[factor], full[factor] - 1)

    def test_a_mismatched_pin_sets_intact_to_nothing(self):
        self.assertEqual(self.counts(dict(FULL, mismatch=True))["intact"], 0)
        self.assertEqual(self.counts(FULL)["intact"], 6)

    def test_an_empty_half_collapses_the_ticket(self):
        for half, empty in (("constraint", {"ci_jobs": []}),
                            ("adaptation", {"merged": False, "completed": False, "handoff": False, "built_on": []})):
            with self.subTest(half=half):
                g = plan_walk.ticket_grade(plan_walk.grade_items(dict(FULL, **empty)), False)
                self.assertEqual((g["grade"], g["levels"][2], g["lowest"]), ("collapsed", 0, half))

    def test_the_full_score_comes_only_with_uptake(self):
        close = dict(FULL, rule_claims=["rule-99-01", "rule-99-02", "rule-99-03"],
                     rule_sections=[("docs/design.md", "S"), ("docs/contracts/x.md", "T")],
                     ci_jobs=[("rule-99-01", "rust"), ("rule-99-02", "vectors"), ("rule-99-03", "scan"),
                              ("rule-99-03", "rust")],
                     later_tickets=[], completed=False, handoff=False, built_on=[])
        at_close = plan_walk.ticket_grade(plan_walk.grade_items(close), False)
        self.assertEqual((at_close["grade"], at_close["full"]), ("established", False))
        later = dict(close, later_tickets=["t2"], completed=True, handoff=True, built_on=["b"])
        full = plan_walk.ticket_grade(plan_walk.grade_items(later), False)
        self.assertEqual((full["grade"], full["full"], full["score"]), ("durable", True, 6 * 7 * 8))
        self.assertIn("full score", plan_walk.describe_grade(full))

    def test_a_dispute_marks_only_a_thin_ticket(self):
        thin = dict(FULL, ci_jobs=[("c", "rust")], completed=False, handoff=False, built_on=[])
        self.assertEqual(plan_walk.ticket_grade(plan_walk.grade_items(thin), True)["grade"], "disputed")
        self.assertEqual(plan_walk.ticket_grade(plan_walk.grade_items(thin), False)["grade"], "thin")
        self.assertEqual(plan_walk.ticket_grade(plan_walk.grade_items(FULL), True)["grade"], "established")

    def test_an_unknown_item_kind_is_refused(self):
        with self.assertRaises(ValueError):
            plan_walk.grade_items(FULL, ("intact", "typed-by-hand"))


class GradeInputs(unittest.TestCase):
    """The grade's inputs read from a throwaway repository's plans and tickets."""

    setUp = Snapshots.setUp
    tearDown = Snapshots.tearDown
    snapshot = Snapshots.snapshot

    def test_inputs_come_from_the_record_git_and_the_plans(self):
        g = lambda *a: subprocess.run(["git", "-C", str(self.root), *a], check=True,  # noqa: E731
                                      capture_output=True)
        g("branch", "-M", "main")
        epic = self.root / "development/epics/epic-99-x"
        (epic / "tickets").mkdir(parents=True)
        plan = epic / "plan.spl"
        plan.write_text(PLAN)
        (self.root / "development/epics/epic-98-y").mkdir()
        (self.root / "development/epics/epic-98-y/plan.spl").write_text(
            "; (given epic-99-handoff-accepted) in a comment does not count\n"
            "(claims agent:reviewer (given epic-99-handoff-accepted))\n")
        rec = self.snapshot("Alpha", [{"run": "7", "job": "rust"}])
        rec["context"] = "epic-99"
        rec["claim"][0]["id"] = "rule-99-01"
        ticket = epic / "tickets/E99-T01-a.md"
        ticket.write_text(f"# E99-T01\n\n## Result\n\nDone at `{self.first[:7]}`, run 7.\n")
        (epic / "tickets/E99-T02-b.md").write_text("Depends on [E99-T01](E99-T01-a.md).\n")
        plan_walk.read(plan)
        meta = plan_walk.read.meta
        status = {"rule-99-01": ("strictly-established", [])}
        got = plan_walk.grade_inputs(plan, "a", ticket, rec, status, {"completed-a", "completed-b"},
                                     meta, self.first)
        self.assertTrue(got["plan_match"] and got["pinned"] and got["commit"] and got["merged"])
        self.assertFalse(got["mismatch"])
        self.assertTrue(got["result_names_run"])
        self.assertEqual(got["rule_claims"], ["rule-99-01"])
        self.assertEqual(got["ci_jobs"], [("rule-99-01", "rust")])
        self.assertEqual(got["built_on"], ["b"])
        self.assertEqual(len(got["later_tickets"]), 1)
        self.assertTrue(got["handoff"] and got["completed"])
        self.assertFalse(got["cites_decisions"])
        changed = plan_walk.grade_inputs(plan, "a", ticket, self.snapshot("Beta"), {"c": ("defeated", [])},
                                         set(), meta, self.second)
        self.assertTrue(changed["mismatch"])
        self.assertFalse(changed["completed"])


class StatedOverturns(unittest.TestCase):
    """Each claim's line says what would change its status."""

    def setUp(self):
        self.repo_file = "development/tools/plan_walk.py"
        self.digest = plan_walk.sha256_file(self.repo_file)

    def status(self, claims, plan_held=frozenset({"completed-a"})):
        return plan_walk.walk_ticket("a", record(claims), set(plan_held))

    def test_unknown_unpinned_names_artifacts_to_pin(self):
        overall, status = self.status([{"id": "c", "says": "s",
                                        "artifacts": [{"path": self.repo_file}]}])
        self.assertEqual(overall, "unknown")
        stated = status["c"][2]
        self.assertIn("would become warranted if artifacts_pinned", stated)
        self.assertIn(self.repo_file, stated)
        self.assertNotIn("plan_ready", stated)

    def test_unknown_not_ready_names_plan_ready(self):
        overall, status = self.status([{"id": "c", "says": "s",
                                        "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}],
                                      frozenset())
        self.assertEqual(overall, "unknown")
        self.assertEqual(status["c"][2], "would become warranted if plan_ready holds")

    def test_warranted_names_capture_and_overturns(self):
        overall, status = self.status([{"id": "c", "says": "s",
                                        "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}])
        self.assertEqual(overall, "defeasibly-warranted")
        stated = status["c"][2]
        self.assertIn("would become strictly-established if check_captured holds", stated)
        self.assertNotIn("artifacts_match", stated)
        self.assertIn("artifact-changed", stated)
        self.assertIn("claim-disputed", stated)
        self.assertIn("upstream-blocked", stated)

    def test_defeated_changed_names_condition_and_lift(self):
        _, status = self.status([{"id": "c", "says": "s",
                                  "artifacts": [{"path": self.repo_file, "sha256": "0" * 64}]}])
        stated = status["c"][2]
        self.assertIn("artifact-changed holds", stated)
        self.assertIn("lifts if", stated)

    def test_defeated_disputed_names_condition_and_lift(self):
        _, status = self.status([{"id": "c", "says": "s", "disputed": "reviewer: criterion not met",
                                  "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}])
        stated = status["c"][2]
        self.assertIn("claim-disputed holds", stated)
        self.assertIn("lifts if", stated)

    def test_upstream_blocked_names_condition_and_lift(self):
        overall, status = self.status([{"id": "c", "says": "s",
                                        "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}],
                                      {"completed-a", "upstream-blocked-a"})
        self.assertEqual(overall, "defeated")
        stated = status["c"][2]
        self.assertIn("upstream-blocked holds", stated)
        self.assertIn("lifts if", stated)

    def test_established_names_reopen_conditions(self):
        pinned = [{"path": self.repo_file, "sha256": self.digest}]
        rec = {"trace": plan_walk.TRACE, "subject": "task:a", "context": "epic-99", "goal": "g",
               "path": plan_walk.FOUNDATIONAL, "claim": [{"id": "c", "says": "s", "artifacts": pinned,
                                                            "captured": [{"run": "1", "job": "rust"}]}]}
        overall, status = plan_walk.walk_ticket("a", rec, {"completed-a"}, captured={"c"})
        self.assertEqual(overall, "strictly-established")
        stated = status["c"][2]
        self.assertEqual(stated, "would reopen if any of artifacts_match, check_captured, plan_ready stops holding")

    def test_conditions_come_from_the_rules(self):
        """A body atom and an overturn condition added to the rules show without a code change."""
        claims = [{"id": "c", "says": "s", "artifacts": [{"path": self.repo_file, "sha256": self.digest}]}]
        text = plan_walk.record_rules("a", ["c"])
        text = text.replace('body = [["artifacts_pinned", "?c"], ["plan_ready"]]',
                            'body = [["artifacts_pinned", "?c"], ["plan_ready"], ["claim_disputed", "?c"]]')
        text += '\n[[overturn]]\nid = "late-review"\ntargets = ["warranted"]\nbody = [["plan_ready"]]\n'
        run = plan_walk.reason.run(plan_walk.reason.compile_set(plan_walk.reason.parse_toml(text)), [])
        stated = plan_walk.stated_overturns({"c": ("unknown", [])}, run, [], {}, claims)
        self.assertEqual(stated["c"], "would become warranted if artifacts_pinned, claim_disputed and plan_ready hold")
        stated = plan_walk.stated_overturns({"c": ("defeasibly-warranted", [])}, run, [], {}, claims)
        self.assertIn("late-review", stated["c"])


if __name__ == "__main__":
    unittest.main()
