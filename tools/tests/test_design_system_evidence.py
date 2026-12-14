"""Synthetic admission and reasoning cases for the package keyboard report.

    python3 -B -m unittest discover -s tools/tests -t tools -p test_design_system_evidence.py -v

CI's vectors job runs these, so a record can cite them from its report.
"""

import json
from pathlib import Path
import sys
import unittest

from ref import ontology, reason


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import check_workflow  # noqa: E402

# The vectors job's step that runs these tests.
STEP = ("python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools"
        " -p test_design_system_evidence.py -v")
BUILD = "sha256:" + "1" * 64
OTHER_BUILD = "sha256:" + "2" * 64
COMPONENT = ("CerPagination", "1.0.0", BUILD)
CANDIDATE = ("pagination_candidate", *COMPONENT)
SATISFIED = ("pagination_status", *COMPONENT, "satisfied")
REVIEW_NEEDED = ("pagination_status", *COMPONENT, "review-needed")
CHECK = ("check_pagination", *COMPONENT)


def report(observations, build=BUILD, route="ci-capture"):
    output = {"passed": observations}
    return {
        "tool": "aibu-design-system/package-check",
        "tool_version": "1 Chromium 0",
        "kind": "test-run",
        "path": route,
        "inputs": [build],
        "output_sha256": ontology.output_hash(output),
        "output": output,
    }


def passes(component=COMPONENT):
    return [["pagination_keyboard_passed", *component, width] for width in ("1440", "320")]


class DesignSystemEvidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        text = (ROOT / "spikes/design-system-pagination.toml").read_text(encoding="utf-8")
        cls.rules = reason.compile_set(reason.parse_toml(text))

    def evaluate(self, *reports, pinned=(BUILD,)):
        facts = [CANDIDATE]
        for captured in reports:
            facts.extend(ontology.admit(captured, {"pinned": pinned})["facts"])
        return reason.run(self.rules, facts)

    def test_passing_report_replays_for_the_pinned_package(self):
        captured = report(passes())
        original = self.evaluate(captured)
        self.assertIn(SATISFIED, original.held())
        self.assertNotIn(CHECK, original.held())
        restored = self.evaluate(json.loads(json.dumps(captured)))
        self.assertEqual(original.to_json(), restored.to_json())

    def test_partial_missing_and_wrong_version_or_build_evidence_request_a_check(self):
        other = ("CerPagination", "1.0.0", OTHER_BUILD)
        cases = {
            "missing": (),
            "partial": (report(passes()[:1]),),
            "wrong build": (report(passes(other), build=OTHER_BUILD),),
            "wrong version": (report(passes(("CerPagination", "1.0.1", BUILD))),),
        }
        for case, reports in cases.items():
            with self.subTest(case=case):
                held = self.evaluate(*reports, pinned=(BUILD, OTHER_BUILD)).held()
                self.assertIn(CHECK, held)
                self.assertNotIn(SATISFIED, held)

    def test_conflicting_checked_observations_stay_unresolved(self):
        failed = [["pagination_keyboard_failed", *COMPONENT, "320"]]
        self.assertIn(REVIEW_NEEDED, self.evaluate(report(failed)).held())
        run = self.evaluate(report([*passes(), *failed]))
        self.assertNotIn(SATISFIED, run.held())
        self.assertNotIn(REVIEW_NEEDED, run.held())
        self.assertIn(CHECK, run.held())
        self.assertEqual(run.undecided()[0]["key"], list(COMPONENT))

    def test_pasted_unpinned_and_altered_reports_are_refused(self):
        altered = report(passes())
        altered["output"]["passed"].pop()
        for captured, refusal in (
            (report(passes(), route="paste"), "inferred-path"),
            (report(passes(), build=OTHER_BUILD), "input-not-pinned"),
            (altered, "output-hash-mismatch"),
        ):
            with self.subTest(refusal=refusal), self.assertRaises(ontology.Refused) as caught:
                self.evaluate(captured)
            self.assertEqual(caught.exception.code, refusal)

    def test_ci_s_vectors_job_runs_these_tests(self):
        jobs = check_workflow.load((ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8"))["jobs"]
        job = jobs["vectors"]
        for key in ("if", "continue-on-error"):
            self.assertNotIn(key, job)
        steps = [s for s in job["steps"] if s.get("run") == STEP]
        self.assertEqual(len(steps), 1)
        for key in ("if", "continue-on-error", "shell"):
            self.assertNotIn(key, steps[0])


if __name__ == "__main__":
    unittest.main()
