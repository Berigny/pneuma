"""E51-T05 exercises the batch guard on temporary histories and the actual CI wiring."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import process_tiers as tiers  # noqa: E402

CORE = "crates/pneuma-grade/src/lib.rs"
PRODUCT = "plugins/pneuma/launch.cjs"
SPIKE = "spikes/assistant-eval/src/lib.rs"
OTHER = "spikes/lasting-facts/src/lib.rs"


class ProcessTiers(unittest.TestCase):
    def test_trust_core_and_unknown_paths_always_need_full_records(self):
        protected = [
            f"crates/pneuma-{name}/src/lib.rs" for name in (
                "evidence", "coordinate", "log", "store", "vault", "rules", "decide",
                "grade", "state", "verify", "scan", "future",
            )
        ]
        protected.extend([
            "rules/admission.toml", "scan/terms.txt", "evidence/vectors.json",
            ".github/workflows/ci.yml", "Cargo.lock", "tools/process_tiers.py",
            "spikes/assistant-eval-backup/a", "plugins/pneuma/../../" + CORE,
            "spikes/lasting-facts/../new/foo", "plugins/pneuma/..\\config",
        ])
        for tier in ("product", "experiment"):
            for path in protected:
                with self.subTest(tier=tier, path=path):
                    self.assertFalse(tiers.eligible(path, tier))

    def test_guard_runs_with_history_on_push_and_pull_request(self):
        ci = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        scan = ci.split("\n  scan:\n")[1].split("\n  scale:\n")[0]
        self.assertIn("fetch-depth: 0", scan)
        self.assertIn("\n        run: python3 -I tools/process_tiers.py\n", scan)
        self.assertNotIn("if:", scan)
        self.assertNotIn("continue-on-error:", scan)

    def test_missing_metadata_keeps_the_full_process(self):
        with tempfile.TemporaryDirectory() as d:
            ticket = Path(d) / "development/epics/e/tickets/T.md"
            ticket.parent.mkdir(parents=True)
            ticket.write_text('```record\nsubject = "task:ordinary"\n```\n', encoding="utf-8")
            self.assertEqual(tiers.batches(Path(d)), {})


class MilestoneHistory(unittest.TestCase):
    """Only the throwaway repository under this test's temporary directory is written."""

    def git(self, *args):
        return subprocess.check_output([
            "git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
            "-c", "commit.gpgsign=false", "-c", "core.hooksPath=.git/disabled-hooks",
            "-c", "core.autocrlf=false", *args,
        ], cwd=self.repo).decode().strip()

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        self.git("init", "-q", "--object-format=sha1")
        self.base = self.commit(CORE)

    def commit(self, *paths):
        for path in paths:
            target = self.repo / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text("synthetic\n", encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "-qm", "fixture")
        return self.git("rev-parse", "HEAD")

    def ticket(self, pin, path, name="T1", tier="experiment", run="41"):
        ticket = self.repo / f"development/epics/e/tickets/{name}.md"
        ticket.parent.mkdir(parents=True, exist_ok=True)
        ticket.write_text(f'''```record
commit = "{pin}"
batch = {{ tier = "{tier}", base = "{self.base}" }}
[[claim]]
artifacts = [{{ path = "{path}", sha256 = "{'a' * 64}" }}]
captured = [{{ run = "{run}", job = "vectors" }}]
```
''', encoding="utf-8")

    def test_two_experiments_share_one_milestone(self):
        pin = self.commit(SPIKE, OTHER)
        self.ticket(pin, SPIKE)
        self.ticket(pin, OTHER, name="T2")
        self.assertEqual(tiers.check(self.repo), 1)
        self.ticket(pin, OTHER, name="T2", run="42")
        with self.assertRaisesRegex(ValueError, "shared CI run"):
            tiers.check(self.repo)

    def test_product_eligible_unclaimed_or_unlisted_artifact_rejected(self):
        pin = self.commit(PRODUCT)
        self.ticket(pin, PRODUCT, tier="product")
        self.assertEqual(tiers.check(self.repo), 1)
        self.ticket(pin, "plugins/pneuma/skills/file.md", tier="product")
        with self.assertRaisesRegex(ValueError, "outside the claims"):
            tiers.check(self.repo)
        self.ticket(pin, CORE, tier="product")
        with self.assertRaisesRegex(ValueError, "outside product"):
            tiers.check(self.repo)

    def test_mixed_range_needs_full_records(self):
        self.ticket(self.commit(SPIKE, PRODUCT), SPIKE)
        with self.assertRaisesRegex(ValueError, "full records"):
            tiers.check(self.repo)

    def test_rename_out_of_core_is_still_a_core_change(self):
        (self.repo / CORE).unlink()
        self.ticket(self.commit(SPIKE), SPIKE)
        with self.assertRaisesRegex(ValueError, "full records"):
            tiers.check(self.repo)

    def test_intermediate_core_change_cannot_be_hidden_by_revert(self):
        self.commit("crates/pneuma-scan/src/lib.rs")
        (self.repo / "crates/pneuma-scan/src/lib.rs").unlink()
        self.ticket(self.commit(SPIKE), SPIKE)
        with self.assertRaisesRegex(ValueError, "full records"):
            tiers.check(self.repo)

    def test_unavailable_or_empty_diff_cannot_be_batched(self):
        self.ticket(self.base, SPIKE)
        with self.assertRaisesRegex(ValueError, "empty milestone"):
            tiers.check(self.repo)
        self.ticket("0" * 40, SPIKE)
        with self.assertRaises(subprocess.CalledProcessError):
            tiers.check(self.repo)
        self.ticket("HEAD", SPIKE)
        with self.assertRaisesRegex(ValueError, "base and pin"):
            tiers.check(self.repo)

    def test_merge_cannot_conceal_a_core_change(self):
        self.git("branch", "side")
        self.commit(SPIKE)
        self.git("switch", "-q", "side")
        self.commit("rules/new.toml")
        self.git("switch", "-q", "-")
        self.git("merge", "--no-ff", "-qm", "merge", "side")
        self.ticket(self.git("rev-parse", "HEAD"), SPIKE)
        with self.assertRaisesRegex(ValueError, "full records"):
            tiers.check(self.repo)

    def test_link_inside_allowed_directory_is_refused(self):
        blob = self.git("rev-parse", "HEAD:" + CORE)
        self.git("update-index", "--add", "--cacheinfo", "120000," + blob + "," + SPIKE)
        self.git("commit", "-qm", "link")
        self.ticket(self.git("rev-parse", "HEAD"), SPIKE)
        with self.assertRaisesRegex(ValueError, "regular files"):
            tiers.check(self.repo)

    def test_typo_in_tier_or_misplaced_marker_is_refused(self):
        pin = self.commit(SPIKE)
        self.ticket(pin, SPIKE, tier="experiments")
        with self.assertRaisesRegex(ValueError, "explicit tier"):
            tiers.check(self.repo)
        self.ticket(pin, SPIKE)
        ticket = next(self.repo.glob("development/epics/*/tickets/*.md"))
        lines = ticket.read_text(encoding="utf-8").splitlines()
        lines[2], lines[3] = lines[3], lines[2]
        ticket.write_text("\n".join(lines), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "before the first claim"):
            tiers.check(self.repo)
