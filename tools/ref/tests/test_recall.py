"""The recall reference and generator (docs/contracts/recall.md)."""

import hashlib
import hmac
import unittest

import make_recall_vectors as gen
from ref import ROOT, cases, decide, recall, run

BUILT = {}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def rid(name):
    return "sha256:" + hashlib.sha256(name.encode("ascii")).hexdigest()


def cand(name, **kw):
    c = gen.cand(name, **kw)
    c["seq"] = c["seq"] or "1"
    return c


SEARCH = {"read": "20", "now": "5198", "limit": "20", "of": "1", "unknown": "0"}


class TermsTest(unittest.TestCase):
    def test_lowercased_words_in_order(self):
        self.assertEqual(recall.terms("The Fox, the fox."), ["the", "fox", "the", "fox"])

    def test_only_ascii(self):
        with self.assertRaises(ValueError):
            recall.terms("café")

    def test_json_payload_gives_its_string_values(self):
        got = recall.record_terms([("json", '{"Key":"Value Here","n":12,"t":true}')])
        self.assertEqual(got, ["value", "here"])

    def test_term_id_is_half_an_hmac(self):
        key = bytes(32)
        want = hmac.new(key, b"pneuma-term/1\x00word", hashlib.sha256).hexdigest()[:32]
        self.assertEqual(recall.term_id(key, "word"), want)
        self.assertEqual(len(recall.term_id(key, "")), 32)
        self.assertNotEqual(recall.term_id(key, "word"), recall.term_id(bytes([1] * 32), "word"))


class IndexTest(unittest.TestCase):
    def test_lowercase_version_is_recorded_beside_the_toolchain(self):
        text = (ROOT / "rust-toolchain.toml").read_text(encoding="utf-8")
        self.assertIn(f'char-unicode-version = "{recall.LOWERCASE}"', text)
        self.assertIn(f"lowercase {recall.LOWERCASE}\n", recall.Index(bytes(32)).bytes())

    def test_seq_order(self):
        ix = recall.Index(bytes(32))
        ix.apply(gen.item(1, "a", text="x"))
        for seq in (0, 1):
            with self.assertRaises(recall.RecallFailure) as err:
                ix.apply(gen.item(seq, "b", text="y"))
            self.assertEqual(err.exception.code, "seq-order")
        self.assertEqual(ix.seq, 1)

    def test_erasure_drops_rows_and_empty_scopes(self):
        ix = recall.Index(bytes(32))
        ix.apply(gen.item(1, "a", text="solo"))
        ix.apply(gen.item(2, "e", kind="erasure", blob=False, client=None, scope=None, erases="a"))
        self.assertEqual(ix.docs, {})
        self.assertEqual(ix.postings, {})

    def test_a_lookup_creates_nothing(self):
        ix = recall.Index(bytes(32))
        ix.apply(gen.item(1, "a", text="known"))
        before = ix.bytes()
        self.assertIsNone(ix.lookup(("claude-code", gen.SCOPE), "unknown"))
        self.assertIsNone(ix.lookup(("cursor", gen.SCOPE), "known"))
        self.assertEqual(ix.bytes(), before)


class QueryTest(unittest.TestCase):
    def test_refusals(self):
        self.assertEqual(recall.refusals({"limit": "20"}), [])
        self.assertEqual(recall.refusals({"limit": "21", "cites": "17"}), ["limit-above-20", "cites-above-16"])
        for bad in ("", "02", "+1", "1.0", "١"):
            self.assertEqual(recall.refusals({"limit": "1", "cites": bad}), ["bad-cites"], bad)

    def test_known_places_are_modes(self):
        for address in ("b1", "b6"):
            self.assertIsNotNone(recall.known_mode(address))
        for address in ("b0", "b7", "b1-s3", "b27", "x", ""):
            self.assertIsNone(recall.known_mode(address))

    def test_the_core_abstains_and_agrees_with_the_set(self):
        a = recall.answer(dict(SEARCH, place="b0"), [cand("B")])
        self.assertEqual((a["hits"], a["abstain"], a["checked"]), ([], "unknown-place", []))
        batch = recall.batch(dict(SEARCH, place="b0"), [cand("B")], {rid("B"): False}, {})
        self.assertTrue(decide.unknown_place(dict(batch["query"], includes=None), []))

    def test_order_and_limit(self):
        cs = [cand(n, seq=str(i), grade=g) for i, (n, g) in
              enumerate([("t", "thin"), ("d", "durable"), ("e", "established")], 1)]
        a = recall.answer(dict(SEARCH, limit="2"), cs)
        self.assertEqual([h["record"] for h in a["hits"]], [rid("d"), rid("e")])
        self.assertEqual(a["checked"], [rid("d"), rid("e")])

    def test_use_record_holds_no_words(self):
        caller = {"client": "cursor", "scope": gen.SCOPE, "session": gen.SESSION}
        _, text = recall.use_fact(caller, gen.NOW, [rid("x")])
        self.assertIn(rid("x"), text)
        self.assertIn('"call":"recall"', text)


class GeneratorTest(unittest.TestCase):
    def test_every_case_id_has_a_vector(self):
        files = build()
        names = [c["name"] for f in files.values() for c in f["cases"]]
        markdown = (ROOT / "docs" / "contracts" / "recall.md").read_text(encoding="utf-8")
        self.assertEqual(cases.uncovered(cases.case_ids(markdown), names), [])

    def test_no_problems(self):
        found, _ = run.problems("recall", build(), errors=recall.ERRORS, decimal_members=gen.DECIMAL_MEMBERS)
        self.assertEqual(found, [])

    def test_committed_files_match(self):
        _, texts = run.problems("recall", build(), errors=recall.ERRORS, decimal_members=gen.DECIMAL_MEMBERS)
        self.assertEqual(run.differences(ROOT / "spikes" / "vectors" / "recall", texts), [])


if __name__ == "__main__":
    unittest.main()
