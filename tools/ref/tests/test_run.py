"""A generator's modes through tools/ref/run.py, on a throwaway tree."""

import contextlib
import io
import tempfile
import unittest
from pathlib import Path

from ref import canon, run

CONTRACT = """\
# Demo: contract

| Case | Setup | Expected |
|---|---|---|
| X1 | one | held |
| X2 | two | refused |
"""


def envelope(*names, about="docs/contracts/demo.md section 1"):
    return {
        "about": about,
        "contract": "demo",
        "version": "1",
        "cases": [{"name": n, "input": {"seq": "1"}, "expect": {"held": True}} for n in names],
    }


def build_both():
    return {"one.json": envelope("X1", "X1-shuffled"), "sub/two.json": envelope("X2")}


class Generator(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "docs" / "contracts").mkdir(parents=True)
        self.contract = self.root / "docs" / "contracts" / "demo.md"
        self.contract.write_text(CONTRACT, encoding="utf-8")
        self.folder = self.root / "spikes" / "vectors" / "demo"

    def tearDown(self):
        self.tmp.cleanup()

    def main(self, argv, build=build_both, **kw):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = run.main(argv, "demo", build, root=self.root, **kw)
        return status, err.getvalue()

    def test_write_then_check_passes(self):
        self.assertEqual(self.main([]), (0, "demo: wrote 2 files under spikes/vectors/demo\n"))
        self.assertEqual((self.folder / "one.json").read_text(), canon.dumps(envelope("X1", "X1-shuffled")))
        self.assertEqual(self.main(["--check"]), (0, "demo: 2 vector files match a fresh run\n"))

    def test_a_case_id_in_the_contract_with_no_vector_fails_check(self):
        self.main([])
        self.contract.write_text(CONTRACT + "| X3 | three | held |\n", encoding="utf-8")
        status, err = self.main(["--check"])
        self.assertEqual(status, 1)
        self.assertIn("docs/contracts/demo.md: case X3 has no vector case", err)
        self.assertIn("demo: 1 problem; nothing compared", err)

    def test_a_case_id_with_no_vector_fails_write_and_writes_nothing(self):
        status, err = self.main([], build=lambda: {"one.json": envelope("X1", "X10-not-x1")})
        self.assertEqual(status, 1)
        self.assertIn("case X2 has no vector case", err)
        self.assertNotIn("case X1 ", err)
        self.assertFalse(self.folder.exists())

    def test_a_malformed_case_table_fails(self):
        self.main([])
        self.contract.write_text(CONTRACT + "| X1-X3 | more | held |\n", encoding="utf-8")
        status, err = self.main(["--check"])
        self.assertEqual(status, 1)
        self.assertIn("line 7: a case table row whose first cell is not one case id", err)

    def test_a_missing_contract_fails(self):
        self.contract.unlink()
        status, err = self.main([])
        self.assertEqual(status, 1)
        self.assertIn("docs/contracts/demo.md: no such contract", err)

    def test_a_bad_envelope_fails_and_writes_nothing(self):
        def build():
            bad = envelope("X1", "X2")
            bad["cases"][0]["error"] = "refused"
            bad["cases"][1]["input"]["seq"] = 1
            return {"one.json": bad}

        status, err = self.main([], build=build)
        self.assertEqual(status, 1)
        self.assertIn("one.json: $.cases[0]: expect-and-error", err)
        self.assertIn("one.json: $.cases[1].input.seq: decimal-not-string", err)
        self.assertFalse(self.folder.exists())

    def test_the_file_must_name_this_contract(self):
        status, err = self.main([], build=lambda: {"one.json": envelope("X1", "X2", about="docs/contracts/other.md")})
        self.assertEqual(status, 1)
        self.assertIn("one.json: $.about: bad-about", err)

    def test_errors_outside_the_contracts_enum_fail(self):
        def build():
            value = envelope("X1", "X2")
            del value["cases"][1]["expect"]
            value["cases"][1]["error"] = "tainted"
            return {"one.json": value}

        self.assertEqual(self.main([], build=build, errors={"tainted"})[0], 0)
        status, err = self.main([], build=build, errors={"not-captured"})
        self.assertEqual(status, 1)
        self.assertIn("unknown-error-code", err)

    def test_text_the_writer_refuses_fails(self):
        def build():
            value = envelope("X1", "X2")
            value["cases"][0]["expect"]["word"] = "caf" + chr(0xE9)
            return {"one.json": value}

        status, err = self.main([], build=build)
        self.assertEqual(status, 1)
        self.assertIn("one.json: $.cases[0].expect.word: not-ascii", err)
        self.assertEqual(err.count("$.cases[0].expect.word"), 1)

    def test_file_names_stay_inside_the_folder(self):
        for rel in ("../escape.json", "/abs.json", ".hidden.json", "sub/.hidden.json", "a//b.json",
                    "notes.txt", "a\\b.json"):
            with self.subTest(rel):
                status, err = self.main([], build=lambda rel=rel: {rel: envelope("X1", "X2")})
                self.assertEqual(status, 1)
                self.assertIn("a vector file is a .json path inside the generator's folder", err)
        self.assertFalse((self.root / "spikes" / "vectors" / "escape.json").exists())

    def test_an_empty_build_fails(self):
        status, err = self.main([], build=dict)
        self.assertEqual(status, 1)
        self.assertIn("the build gave no files", err)

    def test_check_fails_on_a_changed_a_missing_and_an_extra_file(self):
        self.main([])
        (self.folder / "one.json").write_text(canon.dumps(envelope("X1")), encoding="utf-8")
        (self.folder / "sub" / "two.json").unlink()
        (self.folder / "stray.json").write_text("{}\n", encoding="utf-8")
        (self.folder / "notes.txt").write_text("x\n", encoding="utf-8")
        (self.folder / ".DS_Store").write_text("x\n", encoding="utf-8")
        status, err = self.main(["--check"])
        self.assertEqual(status, 1)
        self.assertEqual(err, "demo: vectors differ from a fresh run: one.json, sub/two.json, notes.txt, stray.json\n")

    def test_check_reads_only_its_own_folder(self):
        self.main([])
        other = self.root / "spikes" / "vectors" / "other"
        other.mkdir()
        (other / "x.json").write_text("{}\n", encoding="utf-8")
        (self.root / "spikes" / "vectors" / "top.json").write_text("{}\n", encoding="utf-8")
        self.assertEqual(self.main(["--check"])[0], 0)

    def test_write_reports_files_it_does_not_write_and_removes_nothing(self):
        self.folder.mkdir(parents=True)
        (self.folder / "old.json").write_text("{}\n", encoding="utf-8")
        status, err = self.main([])
        self.assertEqual(status, 1)
        self.assertIn("files this generator does not write: old.json", err)
        self.assertTrue((self.folder / "old.json").exists())

    def test_cer_checks_run_when_asked(self):
        seen = []
        self.assertEqual(self.main(["--cer", "/cer"], cer_checks=seen.append)[0], 0)
        self.assertEqual(seen, ["/cer"])
        status, err = self.main(["--check", "--cer", "/cer"])
        self.assertEqual(status, 0)
        self.assertIn("demo: no checks against CER for this contract", err)

    def test_contract_checks_read_the_contract_and_the_build(self):
        seen = []

        def checks(markdown, files):
            seen.append((markdown, sorted(files)))
            return ["a table the build does not match"] if "| X3 |" in markdown else []

        self.assertEqual(self.main([], contract_checks=checks)[0], 0)
        self.assertEqual(seen, [(CONTRACT, ["one.json", "sub/two.json"])])
        self.contract.write_text(CONTRACT + "| X3 | three | held |\n", encoding="utf-8")
        status, err = self.main(["--check"], build=lambda: {"one.json": envelope("X1", "X2", "X3")},
                                contract_checks=checks)
        self.assertEqual(status, 1)
        self.assertIn("docs/contracts/demo.md: a table the build does not match", err)
        self.assertIn("demo: 1 problem; nothing compared", err)

    def test_unknown_arguments_are_refused(self):
        for argv in (["--cer"], ["--chek"], ["x"]):
            with self.subTest(argv):
                status, err = self.main(argv)
                self.assertEqual(status, 2)
                self.assertEqual(err, "usage: make_demo_vectors.py [--check] [--cer DIR]\n")

    def test_a_contract_name_must_be_kebab_case(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = run.main([], "Demo", build_both, root=self.root)
        self.assertEqual(status, 1)


if __name__ == "__main__":
    unittest.main()
