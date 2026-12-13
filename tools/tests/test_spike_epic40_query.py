"""The Epic 40 spike's kind profiles as versioned data (E40-T07).

    python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py -v

CI's vectors job runs these, so a ticket can cite them from its report. The
profiles, snapshots and changes here are synthetic, as the spike's are.
"""

import copy
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import check_workflow  # noqa: E402
import spike_epic40_query as spike  # noqa: E402

# The vectors job's step that runs these tests.
STEP = ("python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools"
        " -p test_spike_epic40_query.py -v")
STALE = 'name = "review-needed"'
CONTRADICTS = 'name = "contradicts"'


def plain(value):
    return json.loads(json.dumps(value))


class Base(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rules = spike.load_rules()
        cls.library, cls.current = spike.load_profiles(cls.rules)
        cls.profiles = {k: cls.library[cls.current[k]] for k in spike.KINDS}

    def saved(self, name, profiles=None):
        """A snapshot written under the current profiles, and its result."""
        profiles = profiles or self.profiles
        b = spike.bundle(name, profiles, self.rules)
        facts, admission = spike.facts_of(b)
        return plain(b), plain(spike.read(b, facts, admission, profiles, self.rules))

    def edited(self, kind, *edits):
        """A kind's current profile text with each (old, new) edit made once."""
        text = self.profiles[kind]["text"]
        for old, new in edits:
            self.assertEqual(text.count(old), 1, old)
            text = text.replace(old, new)
        return text.encode("utf-8")

    def assertRefused(self, code, fn, *args):
        with self.assertRaises(spike.Refused) as caught:
            fn(*args)
        self.assertEqual(caught.exception.code, code, str(caught.exception))
        return caught.exception


class Profiles(Base):
    def test_each_kind_s_profile_is_versioned_data_the_run_reads(self):
        self.assertEqual(sorted(self.current), sorted(spike.KINDS))
        for kind in spike.KINDS:
            p = self.profiles[kind]
            data = (spike.PROFILE_DIR / f"{kind}-{p['profile']['version']}.toml").read_bytes()
            self.assertEqual(p["id"], f"pneuma-epic40-{kind}/{p['profile']['version']}")
            self.assertEqual(p["sha256"], spike.canon.sha256_hex(data))
            self.assertEqual([n["node"] for n in p["profile"]["node"]], list("01234567"))
            for key in ("requirement", "default", "exception", "status", "term"):
                self.assertTrue(p["profile"][key], (kind, key))

    def test_a_profile_changed_in_place_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "profiles"
            shutil.copytree(spike.PROFILE_DIR, d)
            spike.load_profiles(self.rules, d)
            f = d / "software-0.1.0.toml"
            f.write_bytes(f.read_bytes().replace(b"Draft save succeeds", b"Draft save works"))
            e = self.assertRefused("profile-changed", spike.load_profiles, self.rules, d)
            self.assertIn("software-0.1.0.toml", e.detail)

    def test_an_index_that_names_no_version_for_a_kind_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "profiles"
            shutil.copytree(spike.PROFILE_DIR, d)
            index = d / spike.INDEX_NAME
            text = index.read_text(encoding="utf-8")
            index.write_text(text.replace('software = "pneuma-epic40-software/0.1.0"\n', ""), encoding="utf-8")
            self.assertRefused("bad-index", spike.load_profiles, self.rules, d)
            index.write_text(text.replace('path = "software-0.1.0.toml"', 'path = "../software-0.1.0.toml"'),
                             encoding="utf-8")
            self.assertRefused("bad-index", spike.load_profiles, self.rules, d)

    def test_a_profile_the_run_cannot_read_is_refused(self):
        node7 = self.profiles["software"]["text"].split("[[node]]\nnode = \"7\"")[1].split("\n\n")[0]
        cases = {
            "seven nodes": ("software", ('[[node]]\nnode = "7"' + node7, "")),
            "a node with no constraint": ("software", ('constraint = "The API release is declared in the inventory."\n', "")),
            "an id that is not its version": ("software", ('version = "0.1.0"', 'version = "0.1.1"')),
            "a rule not in the set": ("obligation", ('rules = ["exception-satisfies"]', 'rules = ["exception-holds"]')),
            "a status the set does not derive": ("software", ('atom = "software_satisfies"', 'atom = "software_ok"')),
            "a status with the wrong arguments": ("software", ('args = ["snapshot", "api"]', 'args = ["snapshot"]')),
            "an unpinned term that affects a conclusion": ("design-system", ('affects = "none"', 'affects = "conclusion"')),
            "no exception": ("obligation", ("[[exception]]\nsays", "[[exceptions]]\nsays")),
        }
        for case, (kind, edit) in cases.items():
            with self.subTest(case=case):
                self.assertRefused("bad-profile", spike.read_profile, self.edited(kind, edit), self.rules)

    def test_no_external_term_affects_a_conclusion(self):
        terms = [t for p in self.profiles.values() for t in p["profile"]["term"]]
        self.assertTrue(terms)
        self.assertEqual({t["affects"] for t in terms}, {"none"})
        bundles = [self.saved(name)[0] for name in spike.SNAPSHOTS]
        self.assertEqual(spike.terms_unread(self.library, bundles), [])
        # A snapshot that names a term is caught.
        bundles[0]["inventory"].append(["snapshot_api", "A", "swo:0000001"])
        self.assertEqual(spike.terms_unread(self.library, bundles), ["swo:0000001"])
        # A rule set that reads a term marked as affecting nothing is caught.
        rules = dict(self.rules, text=self.rules["text"] + '\n# reads iao:0000310\n')
        e = self.assertRefused("bad-profile", spike.read_profile,
                               self.profiles["obligation"]["text"].encode("utf-8"), rules)
        self.assertIn("iao:0000310", e.detail)
        # A term that affects a conclusion is read once it is pinned.
        pinned = self.edited("design-system", ('affects = "none"',
                                               'affects = "conclusion"\nmodule = { module = "m", sha256 = "sha256:00" }'))
        spike.read_profile(pinned, self.rules)


class Snapshots(Base):
    def test_every_snapshot_names_the_profile_id_and_hash_it_used(self):
        want = [{"kind": k, "id": self.profiles[k]["id"], "sha256": self.profiles[k]["sha256"]} for k in spike.KINDS]
        for name in spike.SNAPSHOTS:
            with self.subTest(snapshot=name):
                saved, result = self.saved(name)
                self.assertEqual(saved["profiles"], want)
                self.assertEqual(result["profiles"], want)
                self.assertEqual(saved["rule_set"], {"id": self.rules["id"], "sha256": self.rules["sha256"]})

    def test_a_snapshot_replays_under_the_profile_version_it_recorded(self):
        old = self.profiles["design-system"]
        new = spike.new_version(old, "0.2.0", [(STALE, CONTRADICTS)], self.rules)
        self.assertEqual(new["id"], "pneuma-epic40-design-system/0.2.0")
        self.assertNotEqual(new["sha256"], old["sha256"])
        both = {**self.library, new["id"]: new}
        for name in spike.SNAPSHOTS:
            with self.subTest(snapshot=name):
                saved, result = self.saved(name)
                self.assertEqual(plain(spike.replay(saved, both, self.rules)), [result, "replayed"])
        saved, result = self.saved("B")
        self.assertEqual(result["status"]["design-system"], "review-needed")
        # Under the new version, the result says which profile it used.
        under, code = spike.replay(saved, both, self.rules, use={"design-system": new["id"]})
        self.assertEqual((code, under["status"]["design-system"]), ("replayed", "contradicts"))
        self.assertEqual(under["profiles"][2], {"kind": "design-system", "id": new["id"], "sha256": new["sha256"]})
        self.assertEqual(under["profiles"][:2], saved["profiles"][:2])
        self.assertEqual(under["derivation"], result["derivation"])

    def test_a_replay_refuses_a_profile_or_rule_set_it_cannot_match(self):
        saved, _ = self.saved("B")
        old = self.profiles["design-system"]
        in_place = spike.read_profile(self.edited("design-system", (STALE, CONTRADICTS)), self.rules)
        self.assertEqual(in_place["id"], old["id"])
        self.assertEqual(spike.replay(saved, {**self.library, old["id"]: in_place}, self.rules),
                         (None, "altered-profile"))
        self.assertEqual(spike.replay(saved, {k: v for k, v in self.library.items() if k != old["id"]}, self.rules),
                         (None, "unavailable-profile"))
        self.assertEqual(spike.replay(saved, self.library, self.rules, use={"design-system": self.current["software"]}),
                         (None, "unavailable-profile"))
        for drop in (lambda s: s.pop("profiles"), lambda s: s["profiles"].pop()):
            bare = copy.deepcopy(saved)
            drop(bare)
            self.assertEqual(spike.replay(bare, self.library, self.rules), (None, "no-profile"))
        other = dict(self.rules, sha256="sha256:" + "0" * 64)
        self.assertEqual(spike.replay(saved, self.library, other), (None, "altered-rules"))

    def test_a_new_version_on_disk_is_current_and_old_snapshots_still_replay(self):
        saved, result = self.saved("B")
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "profiles"
            shutil.copytree(spike.PROFILE_DIR, d)
            new = spike.new_version(self.profiles["design-system"], "0.2.0", [(STALE, CONTRADICTS)], self.rules)
            (d / "design-system-0.2.0.toml").write_text(new["text"], encoding="utf-8")
            index = d / spike.INDEX_NAME
            text = index.read_text(encoding="utf-8").replace(
                'design-system = "pneuma-epic40-design-system/0.1.0"', f'design-system = "{new["id"]}"')
            text += f'\n[[profile]]\nid = "{new["id"]}"\npath = "design-system-0.2.0.toml"\nsha256 = "{new["sha256"]}"\n'
            index.write_text(text, encoding="utf-8")
            library, current = spike.load_profiles(self.rules, d)
        self.assertEqual(current["design-system"], new["id"])
        profiles = {k: library[current[k]] for k in spike.KINDS}
        later, later_result = self.saved("B", profiles)
        self.assertEqual(later["profiles"][2]["id"], new["id"])
        self.assertEqual(later_result["status"]["design-system"], "contradicts")
        self.assertEqual(plain(spike.replay(saved, library, self.rules)), [result, "replayed"])


class Run(unittest.TestCase):
    def test_the_spike_runs_and_passes(self):
        done = subprocess.run([sys.executable, "-B", str(ROOT / "tools" / "spike_epic40_query.py")],
                              capture_output=True, text=True, cwd=ROOT, timeout=300)
        self.assertEqual(done.returncode, 0, done.stderr)
        out = json.loads(done.stdout)
        self.assertEqual(sorted(out["snapshots"]), sorted(spike.SNAPSHOTS))
        for name, result in out["snapshots"].items():
            self.assertEqual(result["bundle"]["profiles"], out["profiles"], name)
        self.assertEqual(out["new_version"]["B_as_recorded"]["design-system"], "review-needed")
        self.assertEqual(out["new_version"]["B_under_new"]["design-system"], "contradicts")

    def test_ci_s_vectors_job_runs_the_spike_s_tests(self):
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
