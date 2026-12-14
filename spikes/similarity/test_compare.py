"""The comparison harness's own tests, with the stub model and local files
only: nothing here reaches the network or needs a candidate's files.

    python3 -I -m unittest discover -s spikes/similarity -p 'test_*.py' -v

The tests that need numpy are skipped where it is not installed; the
similarity-models workflow runs them after it installs the runtime.
"""

import contextlib
import hashlib
import io
import json
import math
import random
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import compare

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent

try:
    import numpy  # noqa: F401

    HAVE_NUMPY = True
except ImportError:
    HAVE_NUMPY = False


def cli(*args):
    """Run compare.py in a process of its own: (exit status, stdout, stderr)."""
    done = subprocess.run([sys.executable, "-I", str(HERE / "compare.py"), *args], capture_output=True, text=True,
                          timeout=600)
    return done.returncode, done.stdout, done.stderr


def values(node):
    """Every scalar in a JSON document."""
    if isinstance(node, dict):
        for v in node.values():
            yield from values(v)
    elif isinstance(node, list):
        for v in node:
            yield from values(v)
    else:
        yield node


class Text(unittest.TestCase):
    def test_the_same_seed_gives_the_same_texts(self):
        self.assertEqual(compare.texts(193, 60, 12), compare.texts(193, 60, 12))
        self.assertNotEqual(compare.texts(193, 60, 12), compare.texts(194, 60, 12))

    def test_entries_and_queries_have_the_counts_asked(self):
        entries, queries = compare.texts(7, 40, 9)
        self.assertEqual((len(entries), len(queries)), (40, 9))
        self.assertTrue(all(t.strip() for t in entries + queries))
        # Each of the four languages appears among the entries.
        for marker in (" the ", " le ", " der ", " el "):
            self.assertTrue(any(marker in f" {t.lower()} " for t in entries), marker)

    def test_ids_sort_as_bytes_in_index_order(self):
        ids = [compare.entry_id(i) for i in (0, 8, 9, 99, 49_999)]
        self.assertEqual(ids, sorted(ids, key=lambda s: s.encode()))
        self.assertEqual(compare.entry_id(0), "e0000001")


class Scores(unittest.TestCase):
    # The float adapter's cases (crates/pneuma-similar/tests/parts.rs).
    CASES = ((0.0, 0), (0.5, 50), (0.29, 29), (0.53, 52), (0.999, 99), (0.0099, 0), (0.01, 1), (1.0, 100),
             (1.5, 100), (3.0, 100), (-0.5, 0), (math.nan, 0), (math.inf, 100))

    def test_hundredths_are_the_float_adapter_s(self):
        for score, want in self.CASES:
            self.assertEqual(compare.hundredths(score), want, score)

    def test_the_list_is_by_hundredths_then_index(self):
        h = [50, 70, 70, 10, 70, 0]
        self.assertEqual(compare.select(h, 0, 3), [1, 2, 4])
        self.assertEqual(compare.select(h, 60, 5), [1, 2, 4])
        self.assertEqual(compare.select(h, 0, 6), [1, 2, 4, 0, 3, 5])
        self.assertEqual(compare.select(h, 0, 0), [])
        self.assertEqual(compare.select(h, 71, 5), [])

    @unittest.skipUnless(HAVE_NUMPY, "numpy is not installed here")
    def test_numpy_search_agrees_with_the_pure_one(self):
        pure, fast = compare.Pure(), compare.Numpy()
        rng = random.Random(5)
        for _ in range(200):
            n = rng.randrange(0, 40)
            h = [rng.choice((0, 3, 50, 50, 99, 100)) for _ in range(n)]
            floor, limit = rng.choice((0, 1, 50, 100)), rng.randrange(0, 8)
            array = fast.np.asarray(h, dtype=fast.np.int64)
            self.assertEqual(fast.select(array, floor, limit), pure.select(h, floor, limit), (h, floor, limit))
            self.assertEqual(fast.full(array), pure.full(h))
        column = fast.matrix([[s] for s, _ in self.CASES])
        got = [int(v) for v in fast.hundredths(column, [1.0])]
        self.assertEqual(got, [want for _, want in self.CASES])


class Runs(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        self.out = self.root / "out"
        self.files = self.root / "files"

    def tearDown(self):
        self.dir.cleanup()

    def stub_runs(self, backend="pure"):
        for k in ("1", "2"):
            code, stdout, stderr = cli("run", "--model", "stub", "--run", k, "--files", str(self.files), "--out",
                                       str(self.out), "--entries", "300", "--queries", "20", "--backend", backend)
            self.assertEqual(code, 0, stderr)
            self.assertIn(f"stub run {k}: ran", stdout)
        return [json.loads((self.out / f"run-stub-{k}.json").read_text(encoding="utf-8")) for k in (1, 2)]

    def test_two_runs_of_the_stub_in_two_processes_give_identical_lists(self):
        a, b = self.stub_runs()
        self.assertEqual(a["status"], "ran")
        self.assertEqual(len(a["lists"]), 20)
        self.assertTrue(all(len(x["hits"]) == compare.LIMIT for x in a["lists"]))
        result = compare.same(a, b)
        self.assertEqual((result["identical_lists"], result["identical_vectors"]), ("yes", "yes"))
        self.assertEqual(a["size"]["index_bytes"], str(300 * 64 * 4))
        code, stdout, stderr = cli("summary", "--out", str(self.out), "--model", "stub")
        self.assertEqual(code, 0, stderr)
        self.assertRegex(stdout, r"\| stub \| none \|.*\| yes \| yes \|")
        summary = json.loads((self.out / "summary.json").read_text(encoding="utf-8"))
        self.assertEqual(summary["models"][0]["same"]["identical_lists"], "yes")

    @unittest.skipUnless(HAVE_NUMPY, "numpy is not installed here")
    def test_two_numpy_runs_of_the_stub_give_identical_lists(self):
        a, b = self.stub_runs("numpy")
        self.assertEqual(a["machine"]["search"], "numpy")
        self.assertEqual(compare.same(a, b)["identical_lists"], "yes")

    def test_a_changed_list_is_found(self):
        a, b = self.stub_runs()
        hit = b["lists"][3]["hits"][0]
        hit["hundredths"] = str(int(hit["hundredths"]) - 1)
        result = compare.same(a, b)
        self.assertEqual(result["identical_lists"], "no")
        self.assertEqual(result["first_difference"], "q00004: the first 5 hits")
        b = json.loads(json.dumps(a))
        b["lists"][7]["full_sha256"] = "0" * 64
        self.assertEqual(compare.same(a, b)["first_difference"], "q00008: the full order")
        b = json.loads(json.dumps(a))
        b["seed"] = "194"
        self.assertEqual(compare.same(a, b)["identical_lists"], "not compared")

    def test_every_number_written_is_a_decimal_string(self):
        a, _ = self.stub_runs()
        for v in values(a):
            self.assertIsInstance(v, str, v)

    def repository(self, name, files):
        """A file:// stand-in for a model's repository, holding `files`."""
        spec = compare.models()[name]
        for path, data in files.items():
            dest = self.root / "repo" / spec["repository"] / "resolve" / spec["revision"] / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        return spec, (self.root / "repo").as_uri()

    def test_a_model_whose_files_are_not_served_is_unfetched(self):
        name = next(iter(compare.models()))
        _, base = self.repository(name, {"tokenizer.json": b"{}"})
        code, stdout, stderr = cli("fetch", "--files", str(self.files), "--out", str(self.out), "--model", name,
                                   "--base", base)
        self.assertEqual(code, 0, stderr)
        record = json.loads((self.out / f"fetch-{name}.json").read_text(encoding="utf-8"))
        self.assertEqual(record["status"], "unfetched")
        self.assertIn("no path of the model file was served", record["why"])
        self.assertEqual([t["path"] for t in record["tried"]], ["onnx/model.onnx", "model.onnx"])
        code, stdout, stderr = cli("run", "--model", name, "--run", "1", "--files", str(self.files), "--out",
                                   str(self.out), "--entries", "10", "--queries", "2")
        self.assertEqual(code, 0, stderr)
        run = json.loads((self.out / f"run-{name}-1.json").read_text(encoding="utf-8"))
        self.assertEqual(run["status"], "unfetched")
        summary = compare.summary(self.out, [name])
        self.assertIn(f"| {name} | not fetched: no path of the model file was served", summary)

    def test_a_fetched_file_is_recorded_with_its_size_and_sha256(self):
        name = list(compare.models())[1]
        spec, base = self.repository(name, {"model.onnx": b"model bytes", "tokenizer.json": b"{}"})
        record = compare.fetch_model(spec, self.files, base)
        self.assertEqual(record["status"], "fetched")
        model, tokenizer = record["files"]
        self.assertEqual((model["role"], model["path"], model["bytes"]), ("model", "model.onnx", "11"))
        self.assertEqual(model["sha256"], hashlib.sha256(b"model bytes").hexdigest())
        self.assertEqual(model["pinned"], "no")
        self.assertEqual((tokenizer["path"], tokenizer["bytes"]), ("tokenizer.json", "2"))
        self.assertEqual((self.files / name / "model.onnx").read_bytes(), b"model bytes")

    def test_a_pinned_sha256_refuses_other_bytes(self):
        name = list(compare.models())[1]
        spec, base = self.repository(name, {"model.onnx": b"model bytes", "tokenizer.json": b"{}"})
        spec = json.loads(json.dumps(spec))
        spec["file"][0]["sha256"] = "0" * 64
        record = compare.fetch_model(spec, self.files, base)
        self.assertEqual(record["status"], "unfetched")
        self.assertIn("not the pinned", record["why"])

    def test_a_count_that_is_not_a_decimal_string_is_refused(self):
        for args in (("--entries", "050"), ("--queries", "0"), ("--seed", "x"), ("--entries", "1000001")):
            stderr = io.StringIO()
            with contextlib.redirect_stdout(io.StringIO()):
                code = compare.main(["run", "--model", "stub", "--run", "1", "--files", str(self.files), "--out",
                                     str(self.out), *args], err=stderr)
            self.assertEqual(code, 2, args)
            self.assertIn("compare.py:", stderr.getvalue())


class Candidates(unittest.TestCase):
    def test_the_candidates_are_design_12_item_3_s(self):
        design = (ROOT / "docs" / "design.md").read_text(encoding="utf-8")
        item = next(line for line in design.splitlines() if line.startswith("3. **The similarity model.**"))
        names = list(compare.models())
        self.assertEqual(len(names), 2)
        for name in names:
            self.assertIn(name, item)

    def test_names_lists_them(self):
        code, stdout, stderr = cli("names")
        self.assertEqual(code, 0, stderr)
        self.assertEqual(stdout.split(), list(compare.models()))


if __name__ == "__main__":
    unittest.main()
