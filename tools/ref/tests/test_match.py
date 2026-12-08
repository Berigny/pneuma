"""The match reference and generator (docs/contracts/match.md)."""

import hashlib
import time
import unittest
from unittest import mock

import make_match_vectors as gen
from ref import ROOT, match

CONTRACT = ROOT / "docs" / "contracts" / "match.md"
BUILT = {}
H = hashlib.sha256(b"a synthetic record").hexdigest()
P = match.CITATION_PREFIX


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


class NormaliseTest(unittest.TestCase):
    def test_compare(self):
        for text, want in (("a\r\nb", "a\nb"), ("a\rb", "a\nb"), ("a\r\r\nb", "a\n\nb"), ("a\n\rb", "a\n\nb"),
                           ("a   b", "a b"), ("  a  ", " a "), ("a\t\tb", "a\t\tb"), ("a\xa0\xa0b", "a\xa0\xa0b"),
                           ("caf\xe9", "caf\xe9"), ("cafe\U00000301", "cafe\U00000301"), ("", "")):
            with self.subTest(text=text):
                self.assertEqual(match.normalise(text), want)

    def test_witness(self):
        for text, want in ((" \n a  b \n ", "a b"), ("\r\nx\r\n", "x"), ("\tx\t", "\tx\t"), (" \n ", ""),
                           ("a\n\nb", "a\n\nb"), (" \xa0x\xa0 ", "\xa0x\xa0")):
            with self.subTest(text=text):
                self.assertEqual(match.normalise(text, "witness"), want)

    def test_without_each_step(self):
        self.assertEqual(match.normalise("a\r\nb", "compare", "crlf-and-cr-to-lf"), "a\r\nb")
        self.assertEqual(match.normalise("a  b", "compare", "collapse-u0020"), "a  b")
        self.assertEqual(match.normalise(" a ", "witness", "trim-u0020-lf"), " a ")
        # A step the normalisation does not apply changes nothing.
        self.assertEqual(match.normalise(" a ", "compare", "trim-u0020-lf"), " a ")

    def test_witness_equal(self):
        self.assertTrue(match.witness_equal(" x\r\n", "x"))
        self.assertFalse(match.witness_equal("caf\xe9", "cafe\U00000301"))
        self.assertFalse(match.witness_equal("a\tb", "a b"))

    def test_bad_names_are_failures(self):
        with self.assertRaises(match.MatchFailure):
            match.normalise("x", "quote")
        with self.assertRaises(match.MatchFailure):
            match.normalise("x", "compare", "nfc")


class CheckStepsTest(unittest.TestCase):
    def test_exact_lists_are_accepted_in_any_order(self):
        self.assertEqual(match.check_steps("compare", ["collapse-u0020", "crlf-and-cr-to-lf"]), [])
        self.assertEqual(match.check_steps("witness", list(reversed(match.NORM_STEPS))), [])
        self.assertEqual(match.check_steps("compare", ["collapse-u0020", "crlf-and-cr-to-lf", "collapse-u0020"]), [])

    def test_every_problem_in_order(self):
        self.assertEqual(match.check_steps("compare", ["nfc", "trim-u0020-lf", "nfc", "collapse-u0020"]),
                         [("unknown-step", "nfc"), ("step-not-applied", "trim-u0020-lf"),
                          ("step-not-named", "crlf-and-cr-to-lf")])
        self.assertEqual(match.check_steps("witness", []),
                         [("step-not-named", s) for s in match.NORM_STEPS])


class CitationsTest(unittest.TestCase):
    def test_the_exact_form(self):
        self.assertEqual(match.citations(f"see {P}{H}."), ["sha256:" + H])
        self.assertEqual(match.citations(f"{P}{H}/x"), ["sha256:" + H])
        self.assertEqual(match.citations(f"\xe9{P}{H}\xe9"), ["sha256:" + H])

    def test_refused(self):
        for reply in (f"{P}{H.upper()}", f"{P}{H}0", f"{P}{H}z", f"{P}{H}G", f"x{P}{H}", f"X{P}{H}", f"-{P}{H}",
                      f"{P}{H[:63]}", f"{P}{H[:63]}g end", f"{P} {H}", f"RECORD://sha256:{H}",
                      f"record://SHA256:{H}", f"sha256:{H}"):
            with self.subTest(reply=reply):
                self.assertEqual(match.citations(reply), [])

    def test_once_each_in_first_order(self):
        other = hashlib.sha256(b"another synthetic record").hexdigest()
        reply = f"{P}{other} {P}{H} {P}{other}"
        self.assertEqual(match.citations(reply), ["sha256:" + other, "sha256:" + H])
        self.assertEqual(match.citations(reply, "once-each"), ["sha256:" + other, "sha256:" + H, "sha256:" + other])

    def test_without_each_rule(self):
        self.assertEqual(match.citations(f"{P}{H.upper()}", "lowercase-hex"), ["sha256:" + H.upper()])
        self.assertEqual(match.citations(f"{P}{H}0", "ends-after-the-id"), ["sha256:" + H])
        self.assertEqual(match.citations(f"x{P}{H}", "scheme-starts-here"), ["sha256:" + H])
        # Upper case counts as a letter on both sides, and only hex counts
        # as a digit when lower case is not asked for.
        self.assertEqual(match.citations(f"{P}{H}G", "ends-after-the-id"), ["sha256:" + H])
        self.assertEqual(match.citations(f"X{P}{H}", "scheme-starts-here"), ["sha256:" + H])
        self.assertEqual(match.citations(f"{P}{H[:63]}g end", "lowercase-hex"), [])
        with self.assertRaises(match.MatchFailure):
            match.citations("x", "exact")

    def test_many_distinct_ids_each_once(self):
        # Section 3.2: 100,000 distinct ids, the crate's test's, each cited
        # twice, are each cited once, in order, in under ten seconds by the
        # wall clock. The set beside the list took about 0.4 seconds; a
        # search of the list took over a minute.
        ids = [f"{i * 0x9E3779B97F4A7C15 % 2**64:064x}" for i in range(100_000)]
        reply = "".join(f"see {P}{h}\n" for _ in range(2) for h in ids)
        start = time.monotonic_ns()
        got = match.citations(reply)
        took = time.monotonic_ns() - start
        self.assertEqual(got, ["sha256:" + h for h in ids])
        self.assertLess(took, 10 * 10**9, f"{took // 10**6} ms")


class JsonTest(unittest.TestCase):
    def test_strings_in_document_order(self):
        self.assertEqual(match.json_pieces('{"a": "b", "c": {"d": ["e", 1, true, null]}}'), ["b", "e"])
        self.assertEqual(match.json_pieces('{"k": "1", "k": "2"}'), ["1", "2"])
        self.assertEqual(match.json_pieces(' \t\r\n"x" '), ["x"])
        self.assertEqual(match.json_pieces("[1e400, -0.5E-3, 0]"), [])

    def test_keep(self):
        text = '{"a": [1, true, "s\\n"]}'
        self.assertEqual(match.json_pieces(text, ("keys",)), ["a", "s\n"])
        self.assertEqual(match.json_pieces(text, ("numbers",)), ["1", "s\n"])
        self.assertEqual(match.json_pieces(text, ("literals",)), ["true", "s\n"])
        self.assertEqual(match.json_pieces(text, ("raw",)), ["s\\n"])

    def test_escapes(self):
        self.assertEqual(match.decode_string('"\\u00e9\\u00C9"'), "\xe9\xc9")
        self.assertEqual(match.decode_string('"\\ud83d\\ude00"'), "\U0001f600")
        self.assertEqual(match.decode_string('"\\"\\\\\\/\\b\\f\\n\\r\\t"'), '"\\/\b\f\n\r\t')
        for token in ('"\\ud800"', '"\\udc00"', '"\\ud800\\u0041"', '"\\x41"', '"\\u12"', '"\\u12G4"'):
            with self.subTest(token=token):
                self.assertIsNone(match.decode_string(token))

    def test_not_json(self):
        for text in ("", " ", "[1,]", "{'a': 1}", "[01]", "[1.]", "[.5]", "[+1]", "[-]", "[1e]", "NaN",
                     '"a\tb"', "\U0000feff[]", "[\f1]", "[\xa01]", '{"a" 1}',
                     "{1: 2}", "[1 2]", "]", '{"a": 1]', "tru", "True", "[]x", '"abc\\', "[[]", "{"):
            with self.subTest(text=text):
                self.assertIsNone(match.json_pieces(text))

    def test_deep_nesting(self):
        self.assertEqual(match.json_pieces("[" * 5000 + '"x"' + "]" * 5000), ["x"])


class TextViewTest(unittest.TestCase):
    def test_parts(self):
        self.assertEqual(match.text_view([("text", "a\r\n b"), ("json", '["c", 1]'), ("text", "")]), "a\r\n b\nc\n")
        self.assertEqual(match.text_view([("json", "{broken")]), "{broken")
        self.assertEqual(match.text_view([("json", "[1]"), ("text", "x")]), "x")
        self.assertEqual(match.text_view([]), "")

    def test_without_each_rule(self):
        parts = [("json", '{"k": [1, null, "a\\u00e9"]}'), ("json", "x"), ("text", "t")]
        self.assertEqual(match.text_view(parts), "a\xe9\nx\nt")
        self.assertEqual(match.text_view(parts, "keys-left-out"), "k\na\xe9\nx\nt")
        self.assertEqual(match.text_view(parts, "numbers-left-out"), "1\na\xe9\nx\nt")
        self.assertEqual(match.text_view(parts, "literals-left-out"), "null\na\xe9\nx\nt")
        self.assertEqual(match.text_view(parts, "unescaped"), "a\\u00e9\nx\nt")
        self.assertEqual(match.text_view(parts, "line-between-pieces"), "a\xe9xt")
        self.assertEqual(match.text_view(parts, "bytes-if-unparsed"), "a\xe9\nt")

    def test_bad_names_are_failures(self):
        with self.assertRaises(match.MatchFailure):
            match.text_view([("xml", "<a/>")])
        with self.assertRaises(match.MatchFailure):
            match.text_view([], "sorted")


class WordBreakFileTest(unittest.TestCase):
    def test_lines(self):
        text = "# header\n\xf7 0061 \xd7 0062 \xf7 0020 \xf7\t# a comment\n\n\xf7 00E9 \xf7 1F600 \xf7\n"
        self.assertEqual(match.word_break_cases(text),
                         [(2, "ab ", [0, 2, 3]), (4, "\xe9\U0001f600", [0, 2, 6])])

    def test_a_bad_item_is_a_failure(self):
        with self.assertRaises(match.MatchFailure):
            match.word_break_cases("\xf7 006G \xf7\n")

    def test_the_committed_file(self):
        data = gen.WORD_BREAK.read_bytes()
        self.assertEqual(hashlib.sha256(data).hexdigest(), match.WORD_BREAK_SHA256)
        cases = match.word_break_cases(data.decode("utf-8"))
        self.assertEqual(len(cases), 1944)


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual({name: len(f["cases"]) for name, f in files.items()},
                         {"word-break.json": 1944, "words.json": 26, "normalise.json": 47, "witness.json": 17,
                          "citations.json": 35, "text-view.json": 78})
        for f in files.values():
            self.assertEqual((f["contract"], f["version"]), ("match", "1"))

    def test_the_header_travels_with_the_data(self):
        about = build()["word-break.json"]["about"]
        self.assertIn("(C) 2025 Unicode(R), Inc.", about)
        self.assertIn("For terms of use and license, see https://www.unicode.org/terms_of_use.html", about)

    def test_another_file_is_refused(self):
        changed = gen.WORD_BREAK.read_bytes().replace(b"\xc3\xb7 0061", b"\xc3\x97 0061", 1)
        with mock.patch.object(gen, "WORD_BREAK", mock.Mock(read_bytes=lambda: changed,
                                                            relative_to=gen.WORD_BREAK.relative_to)):
            with self.assertRaises(gen.Failed):
                gen.build_word_break()

    def test_the_golden_counts(self):
        counts = [len(c["expect"]["words"]) for c in build()["words.json"]["cases"] if c["name"].startswith("U2")]
        self.assertEqual(counts, [9, 4, 5, 8, 9, 1, 2])

    def test_contract_tables_match(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.contract_problems(markdown, build()), [])

    def test_contract_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = build()
        plants = {
            "a step renamed": ("| `collapse-u0020` | each run", "| `collapse-spaces` | each run"),
            "the step table missing": ("| Step | What it does |", "| Name | What it does |"),
            "a part whose case does not change": ("| `once-each` | `CitationRule::ALL` | `citations_without` | "
                                                  "`U14-repeated` |",
                                                  "| `once-each` | `CitationRule::ALL` | `citations_without` | "
                                                  "`U14-none` |"),
            "a view rule with a citation seam": ("| `unescaped` | `ViewRule::ALL` | `text_view_without` |",
                                                 "| `unescaped` | `ViewRule::ALL` | `citations_without` |"),
            "a step under the wrong list": ("| `trim-u0020-lf` | `NormStep::ALL` |", "| `trim-u0020-lf` | `ViewRule::ALL` |"),
            "parts out of order": ("| `keys-left-out` | `ViewRule::ALL` |", "| `key-left-out` | `ViewRule::ALL` |"),
            "a code whose case gives another": ("`U9-trim-in-compare` |", "`U9-unknown` |"),
            "the code table missing": ("| Code | Meaning |", "| Error | Meaning |"),
            "the file's hash changed": (match.WORD_BREAK_SHA256 + "`, 1,944", "0" * 64 + "`, 1,944"),
            "the copy's URL changed": ("unicode-org/unicodetools/main/", "unicode-org/unicodetools/dev/"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))

    def test_no_float_in_any_file(self):
        def walk(value):
            if isinstance(value, float):
                self.fail(f"a float: {value}")
            if isinstance(value, dict):
                for v in value.values():
                    walk(v)
            if isinstance(value, list):
                for v in value:
                    walk(v)

        for f in build().values():
            walk(f)


if __name__ == "__main__":
    unittest.main()
