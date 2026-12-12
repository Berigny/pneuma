"""The similar reference and generator (docs/contracts/similar.md)."""

import itertools
import unittest

import make_similar_vectors as gen
from ref import ROOT, match, similar

BUILT = {}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


class WordsTest(unittest.TestCase):
    def test_every_ascii_line_of_the_test_file(self):
        text = (ROOT / "tools" / "ref" / "unicode" / "WordBreakTest.txt").read_text(encoding="utf-8")
        lines = [(n, s, b) for n, s, b in match.word_break_cases(text) if s.isascii()]
        self.assertEqual(len(lines), 477)
        for number, string, breaks in lines:
            with self.subTest(line=number):
                self.assertEqual(similar.ascii_breaks(string), breaks)

    def test_the_golden_sentence(self):
        self.assertEqual(similar.words("The quick brown fox can't jump 32.3 feet, right?"),
                         ["The", "quick", "brown", "fox", "can't", "jump", "32.3", "feet", "right"])

    def test_joiners(self):
        self.assertEqual(similar.words("snake_case U.S.A a:b 3,000.50 e-mail _ __x"),
                         ["snake_case", "U.S.A", "a:b", "3,000.50", "e", "mail", "__x"])

    def test_only_ascii(self):
        with self.assertRaises(ValueError):
            similar.words("café")


class ModelTest(unittest.TestCase):
    def test_buckets(self):
        for w in ("a", "the", "漢"):
            self.assertIn(similar.bucket(w), range(64))
        self.assertNotEqual(similar.bucket("Word"), similar.bucket("word"))

    def test_entry_and_limit(self):
        e = similar.entry("the cat the")
        self.assertEqual(sum(e), 3)
        self.assertEqual(e[similar.bucket("the")], 2)
        self.assertEqual(sum(similar.entry("one two three", 3)), 3)
        with self.assertRaises(similar.ModelFailure) as caught:
            similar.entry("one two three four", 3)
        self.assertEqual(caught.exception.code, "too-many-words")

    def test_version(self):
        self.assertEqual(similar.version(),
                         "pneuma-similar-test/1 unicode=17.0.0 buckets=64 max-words=16777216")
        self.assertEqual(len(similar.version_hash(similar.version())), 64)
        with self.assertRaises(ValueError):
            similar.version(similar.MAX_WORDS + 1)


class HundredthsTest(unittest.TestCase):
    def test_equal_to_the_literal_search(self):
        for a in itertools.product(range(3), repeat=3):
            for b in itertools.product(range(3), repeat=3):
                self.assertEqual(similar.hundredths(a, b), similar.hundredths_by_search(a, b))

    def test_float_boundary(self):
        self.assertEqual(similar.hundredths([0, 1, 0, 1], [1, 1, 0, 0]), 50)
        self.assertEqual(gen.float_form([0, 1, 0, 1], [1, 1, 0, 0]), 49)


class SearchTest(unittest.TestCase):
    def test_ties_by_id_as_bytes(self):
        e = [1, 1]
        got = similar.search({"r9": e, "r10": e, "a": e, "B": e}, e, 0, 5)
        self.assertEqual([r for r, _ in got], ["B", "a", "r10", "r9"])

    def test_floor_and_limit(self):
        entries = {"a": [1, 0], "b": [1, 1], "c": [0, 1]}
        self.assertEqual(similar.search(entries, [1, 0], 70, 5), [("a", 100), ("b", 70)])
        self.assertEqual(similar.search(entries, [1, 0], 0, 1), [("a", 100)])
        self.assertEqual(similar.search(entries, [1, 0], 0, 0), [])

    def test_index_bytes(self):
        got = similar.index_bytes("v", {"b": [1], "a": [0, 2]})
        self.assertEqual(got, b"pneuma-similar-index/1\nv\na 0 2\nb 1\n")
        with self.assertRaises(ValueError):
            similar.index_bytes("v", {"a b": [1]})


class GeneratorTest(unittest.TestCase):
    def test_files(self):
        files = build()
        self.assertEqual(sorted(files), ["model.json", "ties.json"])
        names = [c["name"] for f in files.values() for c in f["cases"]]
        self.assertEqual(len(names), len(set(names)))


if __name__ == "__main__":
    unittest.main()
