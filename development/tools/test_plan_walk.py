"""Tests for plan_walk: SPL plans on pneuma's engine, and ticket records.

Run from the repository root:
    python3 -I -m unittest discover -s development/tools -p 'test_*.py'
No test calls Hence; agreement with Hence is checked by running plan_walk.
"""

import hashlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
import zipfile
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


# A test report as the rust job writes and keeps it (docs/contracts/ci.md,
# section 12), recorded for these tests; its runs and tests are synthetic.
REPORT = (Path(__file__).resolve().parent / "fixtures" / "test-report-rust.json").read_bytes()


def zipped(report=REPORT, name="test-report.json"):
    """The artifact's bytes, as upload-artifact zips one file."""
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr(name, report)
    return buf.getvalue()


def artifact(data=None, name="test-report-rust", expired=False, digest=None):
    data = zipped() if data is None else data
    return {"name": name, "expired": expired,
            "digest": digest if digest is not None else "sha256:" + hashlib.sha256(data).hexdigest(),
            "zip": lambda: data}


def edited(**changes):
    report = json.loads(REPORT)
    report.update(changes)
    return json.dumps(report).encode()


class TestCaptures(unittest.TestCase):
    """A capture that names a test, checked against the job's recorded report."""

    setUp = Snapshots.setUp
    tearDown = Snapshots.tearDown
    snapshot = Snapshots.snapshot

    def fetch(self, *artifacts, conclusion="success"):
        def unread():
            raise AssertionError("a capture without a test read the artifacts")
        listed = (lambda: list(artifacts)) if artifacts != (None,) else unread
        return lambda run_id: {"head_sha": self.first, "path": ".github/workflows/ci.yml",
                               "jobs": [{"name": "fmt, clippy and tests", "conclusion": conclusion}],
                               "artifacts": listed}

    def capture(self, fetch, test="pneuma-x::vectors::t1_every_vector_reads", **more):
        cap = {"run": "7", "job": "rust", **({"test": test} if test else {}), **more}
        rec = self.snapshot("Alpha", [cap])
        self.assertEqual(plan_walk.validate(rec, "a"), [])
        ok, notes, refused = plan_walk.captured_claims(rec, fetch)
        status = plan_walk.walk_ticket("a", rec, {"completed-a"}, self.first, ok)[0]
        return status, notes, refused

    def test_the_test_found_passed_strictly_establishes(self):
        for test in ("pneuma-x::vectors::t1_every_vector_reads",
                     "tests.test_toolchain.Jobs.test_j33_the_repository_s_jobs_pass",
                     # Ignored in the debug build, passed in the release build.
                     "pneuma-x::vectors::t2_all_pairs"):
            with self.subTest(test=test):
                self.assertEqual(self.capture(self.fetch(artifact()), test), ("strictly-established", [], 0))

    def test_the_record_may_pin_the_report_by_its_sha256(self):
        good = hashlib.sha256(REPORT).hexdigest()
        self.assertEqual(self.capture(self.fetch(artifact()), report=good), ("strictly-established", [], 0))
        status, notes, refused = self.capture(self.fetch(artifact()), report="0" * 64)
        self.assertEqual((status, refused), ("defeasibly-warranted", 1))
        self.assertIn("not the one the record pins", notes[0])

    def test_refused_reports_and_tests_never_establish(self):
        cases = {
            "the test missing": (artifact(), "pneuma-x::vectors::t9_no_such_test", "has no test"),
            "the test failed": (artifact(), "pneuma-x::lib::walk::tests::a_hop_is_refused", "is failed, not ok"),
            "a report from another job": (artifact(zipped(edited(job="vectors"))), None, "is job 'vectors''s, not rust's"),
            "a report from another run": (artifact(zipped(edited(run="8"))), None, "is from run 8"),
            "no report": (artifact(name="test-report-vectors"), None, "has no single artifact test-report-rust"),
            "bytes unlike GitHub's sha256": (artifact(digest="sha256:" + "0" * 64), None, "does not match the sha256"),
            "no sha256 in GitHub's record": (artifact(digest=""), None, "no sha256"),
            "no report file in the artifact": (artifact(zipped(name="other.json")), None, "holds no test-report.json"),
            "another format": (artifact(zipped(edited(format="other/0"))), None, "is not pneuma-test-report/0"),
        }
        for why, (art, test, piece) in cases.items():
            with self.subTest(why):
                status, notes, refused = self.capture(self.fetch(art), test or "pneuma-x::vectors::t1_every_vector_reads")
                self.assertEqual((status, refused), ("defeasibly-warranted", 1))
                self.assertIn("capture refused", notes[0])
                self.assertIn(piece, notes[0])

    def test_a_test_that_never_ran_is_refused(self):
        report = edited(tests=[{"command": 1, "id": "pneuma-x::vectors::t2_all_pairs", "result": "ignored"}])
        status, notes, refused = self.capture(self.fetch(artifact(zipped(report))), "pneuma-x::vectors::t2_all_pairs")
        self.assertEqual((status, refused), ("defeasibly-warranted", 1))
        self.assertIn("never ran", notes[0])

    def test_an_expired_report_is_unverified_not_refused(self):
        status, notes, refused = self.capture(self.fetch(artifact(expired=True)))
        self.assertEqual((status, refused), ("defeasibly-warranted", 0))
        self.assertIn("capture not verified", notes[0])
        self.assertIn("artifact test-report-rust has expired", notes[0])

    def test_a_failed_job_is_refused_before_its_report_is_read(self):
        status, notes, refused = self.capture(self.fetch(None, conclusion="failure"))
        self.assertEqual((status, refused), ("defeasibly-warranted", 1))
        self.assertIn("concluded failure", notes[0])

    def test_a_capture_without_a_test_reads_no_report(self):
        self.assertEqual(self.capture(self.fetch(None), test=None), ("strictly-established", [], 0))

    def test_offline_verifies_no_test(self):
        status, notes, refused = self.capture(None)
        self.assertEqual((status, refused), ("defeasibly-warranted", 0))
        self.assertIn("not verified (offline)", notes[0])

    def test_a_test_and_a_report_pin_must_be_well_formed(self):
        for cap in ({"test": ""}, {"test": 3}, {"report": "0" * 64},
                    {"test": "x", "report": "abc"}):
            with self.subTest(cap=cap):
                rec = self.snapshot("Alpha", [{"run": "7", "job": "rust", **cap}])
                self.assertTrue(plan_walk.validate(rec, "a"))


# Run 48988262609 of the mutants workflow, as GitHub's record gives it, and
# shard 0's outcomes.json from the same run with each outcome's phases and
# logs left out: both recorded from this repository's own public CI.
FIXTURES = Path(__file__).resolve().parent / "fixtures"
MUTANTS_RUN = json.loads((FIXTURES / "mutants-run.json").read_text())
OUTCOMES = json.loads((FIXTURES / "mutants-outcomes.json").read_text())
LIB = "crates/pneuma-screen/src/lib.rs"

MUTANTS_WORKFLOW = """name: mutants
on:
  workflow_dispatch:
  pull_request:
jobs:
  mutants:
    name: cargo-mutants, shard ${{ matrix.shard }} of 8
    runs-on: ubuntu-latest
  hand-mutants:
    name: the hand list
    runs-on: ubuntu-latest
"""


def outcomes(summaries=None, file=LIB):
    """Shard 0's report, with its mutants' summaries or file changed."""
    report = json.loads(json.dumps(OUTCOMES))
    mutants = [o for o in report["outcomes"] if isinstance(o["scenario"], dict)]
    for i, o in enumerate(mutants):
        o["scenario"]["Mutant"]["file"] = file
        if summaries:
            o["summary"] = summaries[i % len(summaries)]
    return json.dumps(report).encode()


class TestMutants(unittest.TestCase):
    """Captures of the mutants workflow, in a throwaway repository: the run
    at the pull request's head, an ancestor of the commit the record pins."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.saved = plan_walk.ROOT
        plan_walk.ROOT = self.root
        g = lambda *a: subprocess.run(["git", "-C", str(self.root), *a], check=True,  # noqa: E731
                                      capture_output=True).stdout.decode().strip()
        self.g = g
        g("init", "-q")
        g("config", "user.email", "test@example.invalid")
        g("config", "user.name", "test")
        write = lambda path, text: (self.root / path).parent.mkdir(parents=True, exist_ok=True) or \
            (self.root / path).write_text(text)  # noqa: E731
        write(".github/workflows/ci.yml", WORKFLOW)
        write(".github/workflows/mutants.yml", MUTANTS_WORKFLOW)
        write(".cargo/mutants.toml", "exclude_re = []\n")
        write("tools/hand_mutants.toml", "[[mutant]]\n")
        write(LIB, "pub fn old() {}\n")
        write("doc.md", DOC)
        g("add", "-A")
        g("commit", "-q", "-m", "an older screen")
        self.older = g("rev-parse", "HEAD")
        write(LIB, "pub fn new() {}\n")
        g("commit", "-qam", "the pull request's head")
        self.head = g("rev-parse", "HEAD")
        write("doc.md", DOC.replace("beta text", "beta changed"))
        g("commit", "-qam", "the merge, where the record is pinned")
        self.pinned = g("rev-parse", "HEAD")
        self.unrelated = g("commit-tree", g("rev-parse", "HEAD^{tree}"), "-m", "no parent")

    def tearDown(self):
        plan_walk.ROOT = self.saved
        self.tmp.cleanup()

    def claim(self, job="mutants", paths=(LIB, ".cargo/mutants.toml"), **cap):
        arts = [{"path": p, "sha256": plan_walk.artifact_hash({"path": p}, self.pinned)} for p in paths]
        return {"id": "c", "says": "s", "artifacts": arts,
                "captured": [{"run": MUTANTS_RUN["id"], "workflow": "mutants", "job": job, **cap}]}

    def record(self, *claims):
        return {"trace": plan_walk.TRACE, "subject": "task:a", "context": "x", "goal": "g",
                "path": plan_walk.FOUNDATIONAL, "commit": self.pinned, "claim": list(claims)}

    def fetch(self, head=None, event=None, conclusions=None, drop=(), shards=None, expired=()):
        """The recorded run, at a commit of this repository, with its jobs
        and its shards' reports as a case needs them."""
        jobs = [dict(j, conclusion=(conclusions or {}).get(j["name"], j["conclusion"]))
                for j in MUTANTS_RUN["jobs"] if j["name"] not in drop]
        reports = {0: outcomes()} if shards is None else shards
        arts = [artifact(zipped(reports.get(k, json.dumps({"outcomes": []}).encode()), "outcomes.json"),
                         name=f"mutants-shard-{k}", expired=k in expired) for k in range(8)]
        return lambda run_id: dict(MUTANTS_RUN, head_sha=head or self.head, event=event or MUTANTS_RUN["event"],
                                   jobs=jobs, artifacts=lambda: arts)

    def check(self, fetch, *claims):
        rec = self.record(*(claims or [self.claim()]))
        self.assertEqual(plan_walk.validate(rec, "a"), [])
        ok, notes, refused = plan_walk.captured_claims(rec, fetch)
        status = plan_walk.walk_ticket("a", rec, {"completed-a"}, self.pinned, ok)[0]
        return status, notes, refused

    def refused(self, fetch, piece, *claims):
        status, notes, refused = self.check(fetch, *claims)
        self.assertEqual((status, refused), ("defeasibly-warranted", 1))
        self.assertIn("capture refused", notes[0])
        self.assertIn(piece, notes[0])
        return notes

    def test_every_shard_passed_at_an_ancestor_whose_artifacts_match(self):
        status, notes, refused = self.check(self.fetch())
        self.assertEqual((status, refused), ("strictly-established", 0))
        self.assertEqual(len(notes), 1)
        self.assertIsInstance(notes[0], plan_walk.Scope)
        self.assertIn("scope only the lines its pull request changed", notes[0])
        self.assertIn(f"{LIB}: 9 caught, 1 unviable, 0 missed, 0 timed out", notes[0])

    def test_a_run_at_the_pinned_commit_itself(self):
        self.assertEqual(self.check(self.fetch(head=self.pinned))[0], "strictly-established")

    def test_the_hand_list(self):
        claim = self.claim("hand-mutants", (LIB, "tools/hand_mutants.toml"))
        status, notes, _ = self.check(self.fetch(shards={}), claim)
        self.assertEqual(status, "strictly-established")
        self.assertIn("scope every hand mutant in tools/hand_mutants.toml", notes[0])
        self.refused(self.fetch(conclusions={"the hand list": "failure"}), "'the hand list' concluded failure", claim)

    def test_both_jobs_in_one_claim(self):
        claim = self.claim(paths=(LIB, ".cargo/mutants.toml", "tools/hand_mutants.toml"))
        claim["captured"].append(dict(claim["captured"][0], job="hand-mutants"))
        status, notes, _ = self.check(self.fetch(), claim)
        self.assertEqual((status, len(notes)), ("strictly-established", 2))

    def test_a_shard_failed_skipped_or_missing_refuses(self):
        for why, kw, piece in (
                ("failed", {"conclusions": {"cargo-mutants, shard 3 of 8": "failure"}}, "shard 3 of 8' concluded failure"),
                ("skipped", {"conclusions": {"cargo-mutants, shard 5 of 8": "skipped"}}, "shard 5 of 8' concluded skipped"),
                ("cancelled", {"conclusions": {"cargo-mutants, shard 0 of 8": "cancelled"}}, "concluded cancelled"),
                ("missing", {"drop": ("cargo-mutants, shard 7 of 8",)}, "no single job named 'cargo-mutants, shard 7 of 8'")):
            with self.subTest(why):
                self.refused(self.fetch(**kw), piece)

    def test_an_ancestor_whose_artifact_differs_refuses_and_names_it(self):
        notes = self.refused(self.fetch(head=self.older), f"an ancestor of {self.pinned[:7]} where {LIB} differs")
        self.assertNotIn(".cargo/mutants.toml", notes[0].split("where")[1])

    def test_a_run_at_an_unrelated_commit_refuses(self):
        self.refused(self.fetch(head=self.unrelated), "neither")
        self.refused(self.fetch(head="f" * 40), "not in this repository")

    def test_the_scope_comes_from_the_event(self):
        _, notes, _ = self.check(self.fetch(event="pull_request"))
        self.assertIn("only the lines its pull request changed (branch finish-E42-T11-E07-T04), "
                      "not the whole workspace", notes[0])
        status, notes, _ = self.check(self.fetch(event="workflow_dispatch"))
        self.assertEqual(status, "strictly-established")
        self.assertIn("scope the whole workspace;", notes[0])
        notes = self.refused(self.fetch(event="push"), "its event, push, gives no scope")
        self.assertIn("scope not read", notes[1])

    def test_a_run_that_tested_nothing_in_the_claims_files_refuses(self):
        self.refused(self.fetch(shards={0: outcomes(file="crates/other/src/lib.rs")}),
                     "show no mutant tested in the claim's files")
        self.refused(self.fetch(shards={}), "show no mutant tested in the claim's files")

    def test_a_missed_or_timed_out_mutant_refuses(self):
        for summary in ("MissedMutant", "Timeout"):
            with self.subTest(summary):
                self.refused(self.fetch(shards={0: outcomes(["CaughtMutant", summary])}), "missed or timed out")

    def test_a_report_expired_is_unverified_and_never_establishes(self):
        status, notes, refused = self.check(self.fetch(expired=(4,)))
        self.assertEqual((status, refused), ("defeasibly-warranted", 0))
        self.assertIn("capture not verified", notes[0])
        self.assertIn("artifact mutants-shard-4 has expired", notes[0])

    def test_a_report_missing_or_unreadable_refuses(self):
        fetch = self.fetch()
        run = fetch("x")
        listed = [a for a in run["artifacts"]() if a["name"] != "mutants-shard-2"]
        self.refused(lambda run_id: dict(run, artifacts=lambda: listed), "no single artifact mutants-shard-2")
        self.refused(self.fetch(shards={1: b"not json"}), "mutants-shard-1 holds no outcomes.json that reads")

    def test_a_workflow_that_is_neither_file_refuses(self):
        claim = self.claim()
        claim["captured"][0]["workflow"] = "nightly"
        self.refused(self.fetch(), "workflow 'nightly' is neither", claim)
        claim["captured"][0]["workflow"] = "mutants"
        self.refused(lambda run_id: dict(self.fetch()(run_id), path=".github/workflows/ci.yml"),
                     "is not the .github/workflows/mutants.yml workflow", claim)

    def test_a_claim_must_pin_the_exclusions_or_the_hand_list(self):
        self.refused(self.fetch(), "must pin .cargo/mutants.toml", self.claim(paths=(LIB,)))
        self.refused(self.fetch(), "must pin tools/hand_mutants.toml", self.claim("hand-mutants", (LIB,)))

    def test_an_unknown_job_or_a_named_test_refuses(self):
        self.refused(self.fetch(), "job nightly is not one of", self.claim("nightly"))
        self.refused(self.fetch(), "names no test", self.claim(test="t"))

    def test_a_ci_capture_is_checked_as_before(self):
        claim = {"id": "c", "says": "s", "artifacts": [{"path": "doc.md", "sha256": plan_walk.artifact_hash(
            {"path": "doc.md"}, self.pinned)}], "captured": [{"run": "7", "workflow": "ci", "job": "rust"}]}
        fetch = lambda run_id: {"head_sha": self.pinned, "path": ".github/workflows/ci.yml",  # noqa: E731
                                "jobs": [{"name": "fmt, clippy and tests", "conclusion": "success"}]}
        self.assertEqual(self.check(fetch, claim), ("strictly-established", [], 0))

    def test_offline_reads_no_scope(self):
        status, notes, refused = self.check(None)
        self.assertEqual((status, refused), ("defeasibly-warranted", 0))
        self.assertIn("not verified (offline)", notes[0])
        self.assertIsInstance(notes[1], plan_walk.Scope)
        self.assertIn("scope not read (offline)", notes[1])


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

    def test_spike_tickets_count_their_contract_and_successor(self):
        spike = self.root / "spikes/spike-01-example"
        (spike / "tickets").mkdir(parents=True)
        plan = spike / "plan.spl"
        plan.write_text(PLAN.replace("E99-", "S01-"))
        ticket = spike / "tickets/S01-T01-a.md"
        ticket.write_text("# S01-T01\n")
        later = self.root / "spikes/spike-02-example"
        (later / "tickets").mkdir(parents=True)
        (later / "tickets/S02-T01-b.md").write_text("Depends on S01-T01-a.md.\n")
        (later / "plan.spl").write_text("(claims agent:reviewer (given spike-01-handoff-accepted))\n")
        rec = record([{"id": "rule-01-01", "says": "s"}])
        rec["context"] = "spike-01"
        _, meta = plan_walk.pneuma_conclusions(plan)
        self.assertEqual(plan_walk.ticket_file(plan, meta["task-a"]), ticket)
        inputs = plan_walk.grade_inputs(plan, "a", ticket, rec,
                                        {"rule-01-01": ("unknown", [])}, set(), meta, None)
        self.assertTrue(inputs["plan_match"] and inputs["handoff"])
        self.assertEqual(inputs["rule_claims"], ["rule-01-01"])
        self.assertEqual(len(inputs["later_tickets"]), 1)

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
