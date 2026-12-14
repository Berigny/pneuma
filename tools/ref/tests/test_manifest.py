"""tools/vectors.toml and the vectors job, on the repository and on
throwaway trees with planted folders."""

import contextlib
import io
import tempfile
import unittest
from pathlib import Path

from ref import ROOT, manifest

# A generator that records each run and passes unless a file says to fail.
FAKE = """\
import sys
from pathlib import Path
root = Path(__file__).resolve().parent.parent
with open(root / "runs.txt", "a") as log:
    log.write(Path(__file__).name + " " + " ".join(sys.argv[1:]) + "\\n")
sys.exit(1 if (root / "fail").exists() else 0)
"""

MANIFEST = """\
[folders]
"." = "tools/make_spike_vectors.py"
dictionaries = "tools/make_spike_vectors.py"
demo = "tools/make_demo_vectors.py"
"""


class Repository(unittest.TestCase):
    def test_the_manifest_claims_every_folder_of_the_repository(self):
        folders = manifest.load(ROOT)
        self.assertEqual(folders, {
            ".": "tools/make_codes_walks_vectors.py",
            "capture": "tools/make_capture_vectors.py",
            "decide": "tools/make_decide_vectors.py",
            "dictionaries": "tools/make_codes_walks_vectors.py",
            "grades": "tools/make_grades_vectors.py",
            "match": "tools/make_match_vectors.py",
            "ontology": "tools/make_ontology_vectors.py",
            "place": "tools/make_place_vectors.py",
            "profile": "tools/make_profile_vectors.py",
            "reason": "tools/make_reason_vectors.py",
            "recall": "tools/make_recall_vectors.py",
            "screen": "tools/make_screen_vectors.py",
            "similar": "tools/make_similar_vectors.py",
            "state": "tools/make_state_vectors.py",
            "subject-walk": "tools/make_subject_vectors.py",
            "synth": "tools/make_synth_vectors.py",
            "vault": "tools/make_vault_vectors.py",
        })
        self.assertEqual(manifest.unclaimed(ROOT, folders), [])
        self.assertEqual(manifest.generators(folders),
                         ["tools/make_codes_walks_vectors.py", "tools/make_capture_vectors.py",
                          "tools/make_decide_vectors.py",
                          "tools/make_grades_vectors.py", "tools/make_match_vectors.py", "tools/make_ontology_vectors.py",
                          "tools/make_place_vectors.py",
                          "tools/make_profile_vectors.py", "tools/make_reason_vectors.py",
                          "tools/make_recall_vectors.py", "tools/make_screen_vectors.py",
                          "tools/make_similar_vectors.py", "tools/make_state_vectors.py", "tools/make_subject_vectors.py",
                          "tools/make_synth_vectors.py", "tools/make_vault_vectors.py"])


class Job(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "tools").mkdir()
        for name in ("spike", "demo"):
            (self.root / "tools" / f"make_{name}_vectors.py").write_text(FAKE, encoding="utf-8")
        self.manifest = self.root / "tools" / "vectors.toml"
        self.manifest.write_text(MANIFEST, encoding="utf-8")
        self.vectors = self.root / "spikes" / "vectors"
        for folder in ("dictionaries", "demo"):
            (self.vectors / folder).mkdir(parents=True)
        (self.vectors / "lattice.json").write_text("{}\n", encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def job(self, argv=()):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = manifest.main(list(argv), root=self.root)
        return status, err.getvalue()

    def runs(self):
        path = self.root / "runs.txt"
        return path.read_text().splitlines() if path.exists() else []

    def test_every_generator_runs_once_with_check(self):
        status, err = self.job()
        self.assertEqual(status, 0, err)
        self.assertEqual(self.runs(), ["make_spike_vectors.py --check", "make_demo_vectors.py --check"])
        self.assertIn("its 2 generators pass --check", err)

    def test_cer_is_passed_to_every_generator(self):
        self.assertEqual(self.job(["--cer", "/cer"])[0], 0)
        self.assertEqual(self.runs(), ["make_spike_vectors.py --check --cer /cer",
                                       "make_demo_vectors.py --check --cer /cer"])

    def test_a_folder_no_generator_claims_fails_the_job(self):
        (self.vectors / "stray").mkdir()
        (self.vectors / "stray" / "x.json").write_text("{}\n", encoding="utf-8")
        for argv in ([], ["--claims-only"]):
            with self.subTest(argv):
                status, err = self.job(argv)
                self.assertEqual(status, 1)
                self.assertIn("spikes/vectors/stray/: no generator in tools/vectors.toml claims this folder", err)

    def test_the_job_still_runs_every_generator_beside_a_stray_folder(self):
        (self.vectors / "stray").mkdir()
        status, _ = self.job()
        self.assertEqual(status, 1)
        self.assertEqual(len(self.runs()), 2)

    def test_claims_only_runs_no_generator(self):
        self.assertEqual(self.job(["--claims-only"])[0], 0)
        self.assertEqual(self.runs(), [])

    def test_a_failing_generator_fails_the_job(self):
        (self.root / "fail").write_text("", encoding="utf-8")
        status, err = self.job()
        self.assertEqual(status, 1)
        self.assertIn("tools/make_spike_vectors.py --check failed", err)
        self.assertIn("tools/make_demo_vectors.py --check failed", err)

    def test_top_level_files_need_the_dot_folder(self):
        self.manifest.write_text(MANIFEST.replace('"." = "tools/make_spike_vectors.py"\n', ""), encoding="utf-8")
        status, err = self.job(["--claims-only"])
        self.assertEqual(status, 1)
        self.assertIn("spikes/vectors/lattice.json: no generator in tools/vectors.toml claims the files", err)

    def test_a_claimed_folder_that_is_missing_fails(self):
        (self.vectors / "demo").rmdir()
        status, err = self.job(["--claims-only"])
        self.assertEqual(status, 1)
        self.assertIn("spikes/vectors/demo/: claimed in tools/vectors.toml but missing", err)

    def test_hidden_names_are_left_alone(self):
        (self.vectors / ".cache").mkdir()
        (self.vectors / ".DS_Store").write_text("", encoding="utf-8")
        self.assertEqual(self.job(["--claims-only"])[0], 0)

    def test_a_manifest_it_cannot_read_fails(self):
        bad = {
            "not TOML": "[folders\n",
            "no folders table": "[other]\nx = 1\n",
            "an unknown table": MANIFEST + "[more]\nx = 1\n",
            "a folder that is not kebab-case": MANIFEST + 'Demo = "tools/make_demo_vectors.py"\n',
            "a path that is no generator": MANIFEST + 'other = "tools/other.py"\n',
            "a generator that does not exist": MANIFEST + 'other = "tools/make_other_vectors.py"\n',
            "a value that is not text": MANIFEST + "other = 3\n",
        }
        for what, text in bad.items():
            with self.subTest(what):
                self.manifest.write_text(text, encoding="utf-8")
                status, err = self.job(["--claims-only"])
                self.assertEqual(status, 1)
                self.assertIn("tools/vectors.toml", err)
        self.manifest.unlink()
        self.assertEqual(self.job(["--claims-only"]), (1, "vectors: 1 problem\n  tools/vectors.toml: missing\n"))

    def test_unknown_arguments_are_refused(self):
        for argv in (["--cer"], ["--claims"], ["x"]):
            with self.subTest(argv):
                self.assertEqual(self.job(argv), (2, manifest.USAGE))


if __name__ == "__main__":
    unittest.main()
