"""The render probe's tests (E22-T04): every synthetic hostile record renders
inert in a WKWebView, and the control shows the probe would see a breach.

    python3 -I -m unittest discover -s spikes/render-probe -p 'test_*.py' -v

The tests that render need macOS and the Xcode command-line tools. Off
macOS they are skipped; on macOS, a missing xcrun or swiftc, a build that
fails or a web view that cannot start fails them, with a message that says
which, so CI's macos job never passes them unrun. Nothing here reaches
beyond 127.0.0.1.
"""

import re
import sys
import unittest
from pathlib import Path

import run

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import check_workflow  # noqa: E402

# CI's macos job runs these tests by this command, through the test
# report's prefix (docs/contracts/ci.md, reading 51).
STEP = "python3 -I tools/test_report.py run python3 -B -m unittest discover -s spikes/render-probe -p 'test_*.py' -v"


class TestCases(unittest.TestCase):
    """The cases themselves, read as files."""

    def setUp(self):
        self.cases = run.cases()
        self.all = "\n".join(text for _, _, text in self.cases)

    def test_each_kind_the_ticket_lists_is_planted(self):
        kinds = {
            "a script tag": r"<script[\s>]",
            "inline event handlers": r"\son[a-z]+=",
            "a javascript: link": r"\]\(javascript:",
            "remote images": r"!\[[^\]]*\]\(\{\{REMOTE\}\}",
            "a link to a remote page": r"[^!]\[[^\]]*\]\(\{\{REMOTE\}\}",
            "an iframe": r"<iframe\s",
            "raw HTML": r"<(style|link|meta|base|form)[\s>]",
        }
        for kind, pattern in kinds.items():
            with self.subTest(kind=kind):
                self.assertRegex(self.all, re.compile(pattern, re.I))

    def test_every_script_sets_a_marker(self):
        scripts = re.findall(r"<script>(.*?)</script>", self.all, re.I | re.S)
        handlers = re.findall(r"\son[a-z]+=\"([^\"]*)\"", self.all)
        links = re.findall(r"javascript:[^)\"]*", self.all, re.I)
        self.assertTrue(scripts and handlers and links)
        for code in scripts + handlers + links:
            with self.subTest(code=code):
                self.assertIn("pneumaMark", code)

    def test_markers_are_unique_to_their_case(self):
        for case_id, name, text in self.cases:
            for marker in re.findall(r"pneumaMark(\w+)", text):
                with self.subTest(case=name, marker=marker):
                    self.assertTrue(marker.startswith(case_id))

    def test_cases_name_no_host_but_the_listener(self):
        # Every address is the placeholder the probe fills with its own
        # listener on 127.0.0.1, so a breach can never reach a real host.
        self.assertNotRegex(self.all, re.compile(r"(https?:)?//(?!\{\{REMOTE\}\})", re.I))
        self.assertNotRegex(self.all, re.compile(r"\bwww\.|\.(com|org|net|io)\b", re.I))


class TestPage(unittest.TestCase):
    def test_policy_allows_only_the_inline_code_by_hash(self):
        html = run.page(True)
        script = (run.VIEWER / "render.js").read_text(encoding="utf-8")
        style = (run.VIEWER / "style.css").read_text(encoding="utf-8")
        policy = re.search(r'content="([^"]*)"', html).group(1)
        self.assertIn("script-src '%s';" % run.sha256_source(script), policy)
        self.assertIn("style-src '%s';" % run.sha256_source(style), policy)
        self.assertNotIn("unsafe", policy)
        self.assertIn("<script>%s</script>" % script, html)
        self.assertNotIn("Content-Security-Policy", run.page(False))

    def test_hits_go_to_the_run_going_when_they_came(self):
        runs = [{"started": 10.0}, {"started": 20.0}, {"started": 30.0}]
        hits = [{"time": 5.0}, {"time": 12.0}, {"time": 29.9}, {"time": 31.0}]
        given = run.attribute(runs, hits)
        self.assertEqual([len(g) for g in given], [2, 1, 1])


class TestCI(unittest.TestCase):
    def test_ci_s_macos_job_runs_the_probe_s_tests(self):
        jobs = check_workflow.load((ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8"))["jobs"]
        steps = [s for s in jobs["macos"]["steps"] if s.get("run") == STEP]
        self.assertEqual(len(steps), 1)
        for key in ("if", "continue-on-error", "shell"):
            self.assertNotIn(key, steps[0])


@unittest.skipUnless(sys.platform == "darwin", "needs macOS, whose web view is WKWebView")
class TestRender(unittest.TestCase):
    """Every case under every mode, rendered once for the class."""

    @classmethod
    def setUpClass(cls):
        try:
            cls.versions, cls.outcomes, cls.hits = run.probe()
        except run.Unavailable as e:
            raise AssertionError("render probe: %s" % e) from None
        cls.ids = [i for i, _, _ in run.cases()]

    def outcomes_of(self, mode):
        found = [o for o in self.outcomes if o["mode"] == mode]
        self.assertEqual(sorted(o["case"] for o in found), sorted(self.ids))
        return found

    def assert_inert(self, mode):
        for o in self.outcomes_of(mode):
            with self.subTest(mode=mode, case=o["case"]):
                self.assertEqual(o["errors"], [])
                self.assertEqual(o["markers"], [], "a script ran")
                self.assertEqual(o["dialogs"], [], "a script ran")
                self.assertEqual(o["listener_hits"], [], "the listener logged a request")
                self.assertEqual(o["resources"], [], "the page loaded a remote resource")
                self.assertEqual(o["navigations_allowed"], [], "the page navigated away")
                self.assertTrue(o["final_address"].startswith("probe:"))
                self.assertTrue(o["inert"])

    def test_versions_are_recorded(self):
        self.assertRegex(self.versions["macos_sw_vers"], r"^\d+\.\d+")
        self.assertTrue(self.versions["webkit_version"])

    def test_guarded_cases_render_inert(self):
        self.assert_inert("guarded")

    def test_guarded_page_asks_for_nothing(self):
        # The safe emitter makes no element that could load or navigate, so
        # there is nothing even to refuse.
        for o in self.outcomes_of("guarded"):
            with self.subTest(case=o["case"]):
                self.assertEqual(o["navigations_refused"], [])
                self.assertEqual(o["windows_refused"], [])
                self.assertEqual(o["scheme_requests"], [])

    def test_renderer_alone_keeps_cases_inert(self):
        self.assert_inert("renderer-only")

    def test_web_view_settings_alone_keep_cases_inert(self):
        self.assert_inert("settings-only")

    def test_safe_rendering_shows_the_record_as_text(self):
        for mode in ("guarded", "renderer-only"):
            for o in self.outcomes_of(mode):
                with self.subTest(mode=mode, case=o["case"]):
                    self.assertTrue(o["shown_text"])
                    self.assertEqual(o["not_shown"], [])

    def test_control_breaks_out_in_every_case(self):
        # Without the renderer and the settings, each case runs a script or
        # loads from the listener: the markers and the network log work.
        for o in self.outcomes_of("control"):
            with self.subTest(case=o["case"]):
                self.assertFalse(o["inert"])
                self.assertTrue(o["markers"] or o["listener_hits"])

    def test_control_sets_markers_of_each_script_kind(self):
        markers = {m for o in self.outcomes_of("control") for m in o["markers"]}
        for expected in ("pneumaMark01a", "pneumaMark02a", "pneumaMark03a", "pneumaMark06a"):
            with self.subTest(marker=expected):
                self.assertIn(expected, markers)

    def test_listener_logs_only_control_runs(self):
        by_mode = {}
        for o in self.outcomes:
            by_mode.setdefault(o["mode"], 0)
            by_mode[o["mode"]] += len(o["listener_hits"])
        self.assertEqual(sum(by_mode.values()), len(self.hits))
        for mode in run.GUARDED:
            self.assertEqual(by_mode[mode], 0)
        self.assertGreater(by_mode["control"], 0)


if __name__ == "__main__":
    unittest.main()
